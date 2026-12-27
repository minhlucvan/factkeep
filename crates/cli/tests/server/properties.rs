//! What the properties of a collection are, over HTTP: names, words, types and choices that change, and no page that does.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, WAIT, until_ready};
use crate::keys::origin;
use crate::people::sign_in;

struct Person<'a>(&'a Server, String);

impl Person<'_> {
    fn post(&self, path: &str, body: &Value) -> Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        self.0.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    fn look(&self, body: &Value) -> Value {
        until_ready(WAIT, "the collection", || self.post("/api/collection", body)).is(200).json()
    }

    fn change(&self, saw: Option<u64>, what: &Value) -> Answer {
        self.post("/v1/do/collection.change", &json!({"in": "teas", "saw": saw, "what": what}))
    }

    fn page(&self, key: &str) -> Value {
        self.0.ask("GET", &format!("/api/page?key={key}"), &[("Cookie", &self.1)], b"").is(200).json()
    }
}

/// The newest version of these teas, each with its front matter and whether it changed.
fn push(server: &Server, key: &str, pages: &[(&str, &str)]) {
    let pages: Vec<Value> = pages
        .iter()
        .map(|(name, front)| {
            let text = format!("---\n{front}\n---\n\nText\n");
            json!({"key": format!("teas/{name}"), "artifact": {"_artifact": {"title": name, "body": {"markdown": text}}}})
        })
        .collect();
    server.post(key, "/v1/team/push", &json!({"artifacts": pages})).is(200);
}

fn put_views(server: &Server, key: &str, saw: Option<u64>, data: &Value) {
    let artifact = json!({"_artifact": {"title": "The views of teas", "body": {"json": data}}});
    let made = json!([{"key": "teas/collection.views", "saw": saw, "artifact": artifact}]);
    server.post(key, "/v1/team/push", &json!({"artifacts": made})).is(200);
}

/// The version and the data of what is stored for the collection.
fn stored(server: &Server, key: &str) -> (u64, Value) {
    let asked = json!({"keys": ["teas/collection.views"], "at": "latest"});
    let found = server.post(key, "/v1/store/get", &asked).is(200).json();
    let record = &found["records"][0];
    (record["version"].as_u64().unwrap(), record["fact"]["value"]["_artifact"]["body"]["json"].clone())
}

fn versions(server: &Server, key: &str, pages: &[&str]) -> Vec<Value> {
    let keys: Vec<String> = pages.iter().map(|name| format!("teas/{name}")).collect();
    let found = server.post(key, "/v1/store/get", &json!({"keys": keys, "at": "latest"})).is(200).json();
    found["records"].as_array().unwrap().iter().map(|one| one["version"].clone()).collect()
}

fn groups(answer: &Value) -> Vec<String> {
    let groups = answer["groups"].as_array().unwrap().iter().map(|group| {
        let rows = group["rows"].as_array().unwrap().iter();
        let rows: Vec<_> = rows.map(|row| row["title"].as_str().unwrap()).collect();
        format!("{}:{}", group["name"].as_str().unwrap_or_default(), rows.join(","))
    });
    groups.collect()
}

fn column<'a>(answer: &'a Value, name: &str) -> &'a Value {
    let columns = answer["columns"].as_array().unwrap();
    columns.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no column {name}: {answer}"))
}

fn described() -> Value {
    json!({
        "format": 2,
        "properties": [
            {"id": "p-stock", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"},
            {"id": "p-status", "field": "status", "type": "status", "choices": [
                {"id": "c-open", "word": "Open"}, {"id": "c-done", "word": "Finished", "was": ["Done"]}]},
            {"id": "p-shelf", "name": "Shelf", "field": "shelf", "removed": true},
        ],
        "views": [
            {"id": "v-low", "name": "Low", "layout": "table", "sort": [{"property": "p-status", "down": false}, {"property": "p-stock", "down": false}],
             "only": {"any": [{"property": "p-stock", "test": "under", "value": "100"},
                              {"property": "p-stock", "test": "missing"}]}},
            {"id": "v-board", "name": "Board", "layout": "board", "by": "p-status", "order": ["p-stock"]},
        ],
    })
}

/// The first test of 3.1. The page of today sends the views as it knows them, in the words of the files. What it cannot
/// say must stay, because the person who saves never saw it.
#[test]
fn a_save_on_the_second_format_loses_nothing() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("ash", "stock: 5\nstatus: Done"), ("elm", "stock_g: 500\nstatus: Open")]);
    put_views(&server, &key, None, &described());
    let ana = Person(&server, sign_in(&server, &key));

    let seen = ana.look(&json!({"in": "teas"}));
    // The same views again change nothing.
    let same = json!({"in": "teas", "saw": 1, "views": {"kinds": seen["kinds"], "views": seen["views"]}});
    let saw = ana.post("/api/collection/save", &same).is(200).json()["saw"].clone();
    assert_eq!((stored(&server, &key), saw), ((1, described()), json!(1)));
    assert_eq!(seen["problem"].as_str().map(|it| it.contains("more than this page")), Some(true), "{seen}");
    assert_eq!(seen["kinds"], json!({"stock_g": "number", "status": "status"}));
    assert_eq!(groups(&seen), [":ash"]);

    // One view is changed, and one is added.
    let mut views = seen["views"].clone();
    views[0]["hide"] = json!(["status"]);
    views.as_array_mut().unwrap().push(json!({"name": "New", "layout": "list", "by": "grower"}));
    let save = json!({"in": "teas", "saw": 1, "views": {"kinds": seen["kinds"], "views": views}});
    assert_eq!(ana.post("/api/collection/save", &save).is(200).json()["saw"], 2);
    let (version, now) = stored(&server, &key);
    let before = described();
    assert_eq!((version, &now["format"]), (2, &json!(2)));
    for at in 0..3 {
        assert_eq!(now["properties"][at], before["properties"][at]);
    }
    let mut low = before["views"][0].clone();
    low["hide"] = json!(["p-status"]);
    assert_eq!((&now["views"][0], &now["views"][1]), (&low, &before["views"][1]));
    assert_eq!(now["properties"][3]["field"], "grower");
    assert_eq!(now["views"][2]["by"], now["properties"][3]["id"]);

    // A filter that the page of today adds counts together with those that it cannot show.
    let mut views = ana.look(&json!({"in": "teas"}))["views"].clone();
    views[0]["only"] = json!([{"field": "status", "test": "is", "value": "Open"}]);
    let save = json!({"in": "teas", "saw": 2, "views": {"kinds": seen["kinds"], "views": views}});
    ana.post("/api/collection/save", &save).is(200);
    let now = stored(&server, &key).1;
    let all = &now["views"][0]["only"]["all"];
    assert_eq!((&all[0], &all[1]["property"]), (&before["views"][0]["only"], &json!("p-status")), "{now}");
}

#[test]
fn what_a_newer_program_wrote_is_not_replaced() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("ash", "stock: 5")]);
    let newer = json!({"format": 3, "new": 1});
    put_views(&server, &key, None, &newer);
    let ana = Person(&server, sign_in(&server, &key));
    let seen = ana.look(&json!({"in": "teas"}));
    assert_eq!(groups(&seen), [":ash"], "nobody is locked out");
    assert!(seen["problem"].as_str().unwrap().contains("update"), "{seen}");
    let save = json!({"in": "teas", "saw": 1, "views": {"views": [{"name": "Mine", "layout": "list"}]}});
    ana.post("/api/collection/save", &save).refused(409, "unreadable");
    ana.change(Some(1), &json!({"type": {"property": "field:stock", "type": "number"}}))
        .refused(409, "unreadable");
    assert_eq!(stored(&server, &key), (1, newer));
}

/// Scenario: properties: An old collection is opened and changed
/// Scenario: properties: A property is renamed
#[test]
fn a_rename_changes_the_collection_and_no_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let server = folder.serve();
    let names = ["ash", "elm", "fir"];
    push(
        &server,
        &key,
        &[("ash", "stock_g: 5\nkind: x"), ("elm", "stock_g: 90\nkind: y"), ("fir", "stock_g: 7")],
    );
    let old = json!({"kinds": {"stock_g": "number"}, "views": [
        {"name": "Low", "layout": "board", "by": "kind", "only": [{"field": "stock_g", "test": "under", "value": "50"}],
         "sort": {"field": "stock_g", "down": true}}]});
    put_views(&server, &key, None, &old);
    let ana = Person(&server, sign_in(&server, &key));
    let first = ana.look(&json!({"in": "teas"}));
    assert_eq!(groups(&first), ["x:ash", "y:", ":fir"]);

    let rename = json!({"rename": {"property": "field:stock_g", "name": "Stock left"}});
    Person(&server, sign_in(&server, &bo)).change(Some(1), &rename).refused(403, "forbidden");
    let tried = json!({"in": "teas", "saw": 1, "try": true, "what": rename});
    Person(&server, sign_in(&server, &bo)).post("/v1/do/collection.change", &tried).refused(403, "forbidden");
    ana.change(None, &rename).refused(409, "conflict");
    let odd = json!({"rename": {"property": "field:stokc", "name": "Stock left"}});
    ana.change(Some(1), &odd).refused(404, "unknown_name");
    assert_eq!(ana.change(Some(1), &rename).is(200).json()["saw"], 2);
    assert_eq!(ana.look(&json!({"in": "teas"}))["saw"], 2, "one new version");

    let seen = ana.look(&json!({"in": "teas"}));
    assert_eq!(groups(&seen), groups(&first));
    assert_eq!(column(&seen, "stock_g")["called"], "Stock left");
    let id = column(&seen, "stock_g")["id"].as_str().unwrap();
    assert!(!id.starts_with("field:"), "{id}");
    assert_eq!(ana.page("teas/ash")["properties"]["list"][0]["called"], "Stock left");
    assert_eq!(versions(&server, &key, &names), [json!(1), json!(1), json!(1)]);
    let back = json!({"rename": {"property": id, "name": ""}});
    ana.change(Some(2), &back).is(200);
    assert_eq!(column(&ana.look(&json!({"in": "teas"})), "stock_g")["called"], "stock_g");
    assert_eq!(ana.change(Some(3), &back).is(200).json()["saw"], 3, "nothing new");
}

/// Scenario: properties: The word in the files changes too
/// Scenario: properties: A value of an old page is changed
/// Scenario: properties: A page has both words
#[test]
fn an_older_word_stays_in_its_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let pages =
        [("ash", "stock: 5"), ("elm", "stock_g: 9"), ("fir", "stock: 1\nstock_g: 2"), ("oak", "x: y")];
    push(&server, &key, &pages);
    let ana = Person(&server, sign_in(&server, &key));
    let word = json!({"word": {"property": "field:stock", "field": "stock_g"}});
    let tried =
        ana.post("/v1/do/collection.change", &json!({"in": "teas", "saw": null, "try": true, "what": word}));
    let tried = tried.is(200).json();
    assert_eq!((&tried["before"]["pages"], &tried["after"]["pages"]), (&json!(2), &json!(3)), "{tried}");
    assert_eq!((&tried["after"]["both"], &tried["saw"]), (&json!(1), &Value::Null), "{tried}");
    ana.change(None, &word).is(200);
    assert_eq!(versions(&server, &key, &["ash", "elm", "fir"]), [json!(1), json!(1), json!(1)]);

    let view =
        json!({"name": "", "layout": "table", "only": [{"field": "stock_g", "test": "over", "value": "3"}]});
    let seen = ana.look(&json!({"in": "teas", "view": view}));
    assert_eq!(groups(&seen), [":ash,elm"], "a filter finds both words");
    assert_eq!((&seen["unclear"]["count"], &seen["unclear"]["rows"][0]["title"]), (&json!(1), &json!("fir")));
    let both = &seen["unclear"]["rows"][0]["both"]["stock_g"];
    assert_eq!(both, &json!([{"name": "stock", "held": "1"}, {"name": "stock_g", "held": "2"}]));
    assert_eq!(seen["groups"][0]["rows"][0]["fields"], json!({"stock_g": "5"}));
    let fir = ana.page("teas/fir");
    assert_eq!(fir["properties"]["list"][0]["both"], json!(["stock_g"]), "{fir}");

    // The table says the word of now, and the page keeps its own.
    let set = |page: &str, name: &str, was: Value, now: &str| {
        ana.post(
            "/api/page/field",
            &json!({"key": format!("teas/{page}"), "name": name, "was": was, "now": now}),
        )
    };
    assert_eq!(set("ash", "stock_g", json!("5"), "6").is(200).json()["fields"]["stock_g"], "6");
    set("oak", "stock_g", Value::Null, "3").is(200);
    let seen = |name: &str| {
        let asked = json!({"keys": [format!("teas/{name}")], "at": "latest"});
        let found = server.post(&key, "/v1/store/get", &asked).is(200).json();
        found["records"][0]["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned()
    };
    assert_eq!(seen("ash"), "---\nstock: 6\n---\n\nText\n");
    assert_eq!(seen("oak"), "---\nx: y\nstock_g: 3\n---\n\nText\n");
    // From the table nobody can say which of the two is meant. In the page a person sees both.
    set("fir", "stock_g", json!({"as_is": "stock: 1, stock_g: 2"}), "7").refused(409, "both");
    set("fir", "stock", json!("1"), "2").is(200);
    assert_eq!(seen("fir"), "---\nstock: 2\nstock_g: 2\n---\n\nText\n");
}

/// Scenario: properties: A choice is renamed
#[test]
fn a_choice_is_renamed_and_no_page_changes() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("ash", "status: Done"), ("elm", "status: Open"), ("fir", "status: Done")]);
    let ana = Person(&server, sign_in(&server, &key));
    let choice = |choice: &str, word: &str| json!({"choice": {"property": "field:status", "choice": choice, "word": word}});
    ana.change(None, &choice("Lost", "Finished")).refused(404, "unknown_name");
    ana.change(None, &choice("Done", "Open")).refused(400, "invalid");
    ana.change(None, &choice("Done", "a\nb")).refused(400, "invalid");
    ana.change(None, &choice("Done", "Finished")).is(200);
    let board = json!({"in": "teas", "view": {"name": "", "layout": "board", "by": "status"}});
    let seen = ana.look(&board);
    assert_eq!(groups(&seen), ["Finished:ash,fir", "Open:elm", ":"]);
    assert_eq!(seen["groups"][0]["rows"][0]["fields"]["status"], "Finished");
    assert_eq!(column(&seen, "status")["values"], json!(["Finished", "Open"]), "each value became a choice");
    assert_eq!(versions(&server, &key, &["ash", "elm", "fir"]), [json!(1), json!(1), json!(1)]);

    // Whoever moves a page says what they saw, and that is the word of now.
    let set = |page: &str, was: &str, now: &str| {
        ana.post(
            "/api/page/field",
            &json!({"key": format!("teas/{page}"), "name": "status", "was": was, "now": now}),
        )
    };
    assert_eq!(set("ash", "Finished", "Finished").is(200).json()["version"], 1, "it is so already");
    assert_eq!(set("ash", "Finished", "Open").is(200).json()["fields"]["status"], "Open");

    let open = column(&seen, "status")["choices"][1]["id"].clone();
    ana.change(Some(1), &json!({"add_choice": {"property": "field:status", "word": "Waiting"}})).is(200);
    ana.change(Some(2), &json!({"remove_choice": {"property": "field:status", "choice": open}})).is(200);
    assert_eq!(
        groups(&ana.look(&board)),
        ["Finished:fir", "Open:ash,elm", "Waiting:", ":"],
        "the pages keep it"
    );
}

/// Scenario: properties: Words become numbers
#[test]
fn a_type_is_tried_first() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let pages: Vec<(String, &str)> = (0..40)
        .map(|at| (format!("t{at:02}"), ["stock: 12", "stock: about 5", "stock:", "kind: x"][at % 4]))
        .collect();
    push(&server, &key, &pages.iter().map(|(name, front)| (name.as_str(), *front)).collect::<Vec<_>>());
    let ana = Person(&server, sign_in(&server, &key));
    let what = json!({"type": {"property": "field:stock", "type": "number"}});
    let ask = |is_try: bool| {
        let body = json!({"in": "teas", "saw": null, "try": is_try, "what": what});
        ana.post("/v1/do/collection.change", &body).is(200).json()
    };
    let tried = ask(true);
    assert_eq!(ana.look(&json!({"in": "teas"}))["saw"], Value::Null, "nothing is written");
    let set = ask(false);
    for answer in [&tried, &set] {
        assert_eq!(
            (&answer["before"]["unfit"], &answer["after"]["unfit"]),
            (&json!(0), &json!(10)),
            "{answer}"
        );
    }
    assert_eq!((&tried["tried"], &set["tried"], &set["saw"]), (&json!(true), &json!(false), &json!(1)));
    let seen = ana.look(&json!({"in": "teas"}));
    assert_eq!(column(&seen, "stock")["unfit"], 10);
    let row = &seen["groups"][0]["rows"][1];
    assert_eq!((&row["fields"]["stock"], &row["unfit"]), (&json!("about 5"), &json!(["stock"])));
    let mark = &ana.page("teas/t01")["properties"]["list"][0];
    assert_eq!((&mark["held"], &mark["unfit"]), (&json!("about 5"), &json!(true)));
    let mine = json!({"id": "", "name": "", "layout": "table", "only": {"property": "field:stock", "test": "unfit"}});
    assert_eq!(ana.look(&json!({"in": "teas", "view": mine}))["groups"][0]["count"], 10);
}

/// Scenario: collection-views: A property was removed
#[test]
fn a_view_names_what_is_gone_and_who_removed_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("ash", "stock: 5\nstatus: Open"), ("elm", "stock_g: 500\nstatus: Open")]);
    put_views(&server, &key, None, &described());
    let (ana, bo) = (Person(&server, sign_in(&server, &key)), Person(&server, sign_in(&server, &bo)));
    ana.change(Some(1), &json!({"remove": {"property": "p-stock"}})).is(200);
    // Someone else changes something later, and it is still Ana who removed it.
    bo.change(Some(2), &json!({"rename": {"property": "p-status", "name": "State"}})).is(200);
    let seen = bo.look(&json!({"in": "teas"}));
    assert_eq!((&seen["groups"], seen["gone"].as_array().unwrap().len()), (&json!([]), 1), "{seen}");
    assert!(seen["total"].is_null(), "no number looks like an answer");
    let gone = &seen["gone"][0];
    assert!(gone["message"].as_str().unwrap().contains("`Stock left`"), "{gone}");
    assert_eq!(gone["by"]["person"], "people/ana");
    assert!(seen["problem"].as_str().unwrap().contains("people/ana"), "{seen}");
    let pressed = bo.look(&json!({"in": "teas", "without": true}));
    assert_eq!(groups(&pressed), [":ash,elm"]);
    assert!(!pressed["columns"].to_string().contains("stock"), "{pressed}");
    assert_eq!(groups(&bo.look(&json!({"in": "teas", "named": "Board"})))[0], "Open:ash,elm");
    bo.change(Some(3), &json!({"rename": {"property": "p-stock", "name": "x"}})).refused(404, "not_found");
}

/// Scenario: collection-views: A question without end
/// Scenario: collection-views: A question has several parts
#[test]
fn a_view_with_a_tree_is_saved_and_has_limits() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(
        &server,
        &key,
        &[
            ("ash", "stock: 5\ngrower: Ben"),
            ("elm", "grower: Ada"),
            ("fir", "stock: 500\ngrower: Ben"),
            ("oak", "stock: 5\ngrower: Carl"),
        ],
    );
    let ana = Person(&server, sign_in(&server, &key));
    let view = |only: Value| {
        json!({"id": "", "name": "Low", "layout": "table", "only": only,
        "sort": [{"property": "field:grower"}, {"property": "field:stock"}]})
    };
    let low = json!({"all": [
        {"any": [{"property": "field:stock", "test": "under", "value": "100"}, {"property": "field:stock", "test": "missing"}]},
        {"not": {"property": "field:grower", "test": "is", "value": "Carl"}}]});
    ana.change(None, &json!({"views": [view(low)]})).is(200);
    assert_eq!(groups(&ana.look(&json!({"in": "teas"}))), [":elm,ash"]);
    let one = json!({"property": "field:stock", "test": "filled"});
    let deep = (0..5).fold(one.clone(), |inner, _| json!({"not": inner}));
    for (only, limit) in [(json!({"any": vec![one; 51]}), "50"), (deep, "4")] {
        let answer = ana.change(Some(1), &json!({"views": [view(only.clone())]}));
        assert!(answer.text().contains(limit), "{}", answer.text());
        answer.refused(400, "invalid");
        let asked = json!({"in": "teas", "view": view(only)});
        ana.post("/api/collection", &asked).refused(400, "invalid");
    }
    assert_eq!(groups(&ana.look(&json!({"in": "teas"}))), [":elm,ash"], "the view of before still works");
    let unknown = json!({"property": "p-9", "test": "filled"});
    ana.change(Some(1), &json!({"views": [view(unknown)]})).refused(400, "invalid");
    ana.change(Some(1), &json!({"views": []})).refused(400, "invalid");
}

/// Scenario: properties: Two properties have one id
#[test]
fn two_properties_with_one_id_are_told() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("ash", "stock: 5\nstatus: Open")]);
    let mut twice = described();
    twice["properties"][1]["id"] = json!("p-stock");
    put_views(&server, &key, None, &twice);
    let ana = Person(&server, sign_in(&server, &key));
    let seen = ana.look(&json!({"in": "teas"}));
    let message = seen["gone"][0]["message"].as_str().unwrap();
    assert!(message.contains("`Stock left`") && message.contains("`status`"), "{message}");
    ana.change(Some(1), &json!({"rename": {"property": "p-shelf", "name": "x"}})).refused(404, "not_found");
}

/// The nearest place above a page that describes properties counts, and only that one.
#[test]
fn the_nearest_place_says_what_a_field_is() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    push(&server, &key, &[("old/ash", "stock: 5"), ("old/deep/elm", "stock: 5")]);
    put_views(&server, &key, None, &described());
    let ana = Person(&server, sign_in(&server, &key));
    let called = |page: &str| ana.page(page)["properties"]["list"][0]["called"].clone();
    assert_eq!(
        (called("teas/old/ash"), called("teas/old/deep/elm")),
        (json!("Stock left"), json!("Stock left"))
    );
    let near = json!({"in": "teas/old/deep", "saw": null, "what": {"rename": {"property": "field:stock", "name": "Rest"}}});
    ana.post("/v1/do/collection.change", &near).is(200);
    assert_eq!((called("teas/old/ash"), called("teas/old/deep/elm")), (json!("Stock left"), json!("Rest")));
}
