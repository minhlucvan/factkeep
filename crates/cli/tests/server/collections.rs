//! A folder of pages as a collection in the web app: its views, and one property at a time.

use std::fmt::Write as _;

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, WAIT, until_ready};
use crate::keys::origin;
use crate::people::sign_in;

struct Person<'a>(&'a Server, String);

impl<'a> Person<'a> {
    fn new(server: &'a Server, key: &str) -> Self {
        Self(server, sign_in(server, key))
    }

    fn post(&self, path: &str, body: &Value) -> Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        self.0.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    fn look(&self, body: &Value) -> Value {
        until_ready(WAIT, "the collection", || self.post("/api/collection", body)).is(200).json()
    }
}

fn page(key: &str, title: &str, text: &str) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}})
}

const GREEN: &str = "---\r\nkind:  green # ours\r\nleft: 90\r\ntested: 2026-02-06\r\nraw: {a: 1}\r\n---\r\n\r\n# Zhu\r\n\r\n* _mild_\r\n";

fn teas(server: &Server, key: &str) {
    let pages = json!([
        page("teas/zhu", "Zhu", GREEN),
        page("teas/old/assam", "Assam", "---\nkind: black\nleft: 810\ntested: 2026-01-30\n---\nstrong\n"),
        page("teas/keemun", "Keemun", "---\nkind: black\nleft: 1200\n---\nsoft\n"),
        page("teas/plain", "Plain", "No fields\n"),
        page("teas-old/x", "Not one of them", "---\nkind: gone\n---\n"),
    ]);
    server.post(key, "/v1/team/push", &json!({"artifacts": pages})).is(200);
}

fn text(server: &Server, key: &str, page: &str) -> (String, u64) {
    let found = server.post(key, "/v1/store/get", &json!({"keys": [page], "at": "latest"})).is(200).json();
    let record = &found["records"][0];
    let text = record["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap();
    (text.to_owned(), record["version"].as_u64().unwrap())
}

/// Each group with the last parts of its keys.
fn groups(answer: &Value) -> Vec<String> {
    let groups = answer["groups"].as_array().unwrap().iter().map(|group| {
        let rows = group["rows"].as_array().unwrap().iter();
        let rows: Vec<_> = rows.map(|row| row["key"].as_str().unwrap().rsplit('/').next().unwrap()).collect();
        format!("{}:{}", group["name"].as_str().unwrap_or_default(), rows.join(","))
    });
    groups.collect()
}

#[test]
fn a_folder_is_a_collection() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    teas(&server, &key);
    let ana = Person::new(&server, &key);
    let all = ana.look(&json!({"in": "teas"}));
    assert_eq!(groups(&all), [":keemun,assam,plain,zhu"]);
    assert_eq!((&all["total"], &all["saw"]), (&json!(4), &Value::Null));
    assert_eq!(all["views"][0]["layout"], "table");
    let kinds: Vec<_> =
        all["columns"].as_array().unwrap().iter().map(|one| (&one["name"], &one["kind"])).collect();
    assert_eq!(kinds[1], (&json!("left"), &json!("number")));
    let zhu = &all["groups"][0]["rows"][3];
    assert_eq!(zhu["title"], "Zhu");
    assert_eq!(zhu["fields"]["kind"], "green");
    assert_eq!(zhu["fields"]["raw"], json!({"as_is": "{a: 1}"}));
    let view = json!({"name": "", "layout": "board", "by": "kind", "hide": ["raw"], "sort": {"field": "left", "down": true}});
    let mut kinds = json!({"in": "teas", "view": view});
    assert_eq!(groups(&ana.look(&kinds)), ["black:keemun,assam", "green:zhu", ":plain"]);
    kinds["words"] = json!("STRONG assam");
    assert_eq!(groups(&ana.look(&kinds)), ["black:assam", "green:", ":"]);
    let words = ana.look(&json!({"in": "teas", "kinds": {"left": "words"}}));
    assert_eq!(words["columns"][1]["kind"], "words", "a kind can be tried before it is saved");
    ana.post("/api/collection", &json!({"in": "teas", "view": {"name": "x", "layout": "cube"}}))
        .refused(400, "invalid");
    assert_eq!(ana.look(&json!({"in": "nothing"}))["total"], 0);
}

#[test]
fn a_calendar_shows_one_month() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    teas(&server, &key);
    let ana = Person::new(&server, &key);
    let mut asked = json!({"in": "teas", "view": {"name": "", "layout": "calendar", "by": "tested"}});
    let newest = ana.look(&asked);
    assert_eq!(newest["month"], "2026-02", "the newest month with a page");
    assert_eq!(groups(&newest), ["2026-02-06:zhu", ":keemun,plain"]);
    asked["month"] = json!("2026-01");
    assert_eq!(groups(&ana.look(&asked)), ["2026-01-30:assam", ":keemun,plain"]);
}

#[test]
fn a_long_group_comes_in_parts() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let mut names = String::new();
    let pages: Vec<Value> = (0..130)
        .map(|number| {
            write!(names, "{number:03},").unwrap();
            page(&format!("teas/{number:03}"), "Tea", "---\nkind: black\n---\n")
        })
        .collect();
    for some in pages.chunks(50) {
        server.post(&key, "/v1/team/push", &json!({"artifacts": some})).is(200);
    }
    let ana = Person::new(&server, &key);
    for (view, name) in [
        (json!({"name": "", "layout": "table"}), Value::Null),
        (json!({"name": "", "layout": "board", "by": "kind"}), json!("black")),
    ] {
        let (mut seen, mut from) = (String::new(), 0);
        while from < 130 {
            let part = ana.look(&json!({"in": "teas", "view": view, "more": {"group": name, "from": from}}));
            assert_eq!(part["groups"].as_array().unwrap().len(), 1);
            let group = &part["groups"][0];
            assert_eq!(group["count"], 130);
            let rows = group["rows"].as_array().unwrap();
            assert!(!rows.is_empty() && rows.len() < 130);
            from += rows.len();
            for row in rows {
                write!(seen, "{},", &row["key"].as_str().unwrap()[5..]).unwrap();
            }
        }
        assert_eq!(seen, names);
    }
}

#[test]
fn a_view_is_there_for_everybody() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let server = folder.serve();
    teas(&server, &key);
    let (ana, bo) = (Person::new(&server, &key), Person::new(&server, &bo));
    let views =
        json!({"kinds": {"left": "words"}, "views": [{"name": "By kind", "layout": "board", "by": "kind"}]});
    let save = |saw: Option<u64>, views: &Value| json!({"in": "teas", "saw": saw, "views": views});
    bo.post("/api/collection/save", &save(None, &views)).refused(403, "forbidden");
    let saved = ana.post("/api/collection/save", &save(None, &views)).is(200).json();
    assert_eq!(saved["saw"], 1);
    let seen = bo.look(&json!({"in": "teas"}));
    assert_eq!(
        (&seen["views"], &seen["saw"]),
        (&json!([{"name": "By kind", "layout": "board", "by": "kind"}]), &json!(1))
    );
    assert_eq!(groups(&seen), ["black:keemun,assam", "green:zhu", ":plain"]);
    assert_eq!(seen["columns"][1]["kind"], "words");
    assert_eq!(seen["total"], 4, "the views are no page");
    let other = json!({"views": [{"name": "Mine", "layout": "list"}]});
    ana.post("/api/collection/save", &save(None, &other)).refused(409, "conflict");
    ana.post("/api/collection/save", &save(Some(1), &json!({"views": []}))).refused(400, "invalid");
    ana.post("/api/collection/save", &save(Some(1), &json!({"views": [{"name": " ", "layout": "list"}]})))
        .refused(400, "invalid");
    assert_eq!(
        ana.post("/api/collection/save", &save(Some(1), &views)).is(200).json()["saw"],
        1,
        "nothing new"
    );
    assert_eq!(ana.post("/api/collection/save", &save(Some(1), &other)).is(200).json()["saw"], 2);
    for (path, word) in [("/api/pages?in=teas", "places"), ("/api/pages/find?words=views", "found")] {
        let answer = server.ask("GET", path, &[("Cookie", &bo.1)], b"").is(200);
        assert!(
            answer.json()[word].is_array() && !answer.text().contains("collection.views"),
            "{}",
            answer.text()
        );
    }
    let twice = json!({"views": [other["views"][0], other["views"][0]]});
    ana.post("/api/collection/save", &save(Some(2), &twice)).refused(400, "invalid");
    // They wait for no decision, so the old list has them neither.
    let home = server.ask("GET", "/api/home", &[("Cookie", &bo.1)], b"").is(200).text().to_owned();
    assert!(home.contains("teas/zhu") && !home.contains("collection.views"), "{home}");
    // Whoever writes nonsense there locks nobody out.
    let odd = json!([{"key": "teas/collection.views", "saw": 2, "artifact": {"_artifact": {"title": "x", "body": {"json": {"views": 1}}}}}]);
    server.post(&key, "/v1/team/push", &json!({"artifacts": odd})).is(200);
    let seen = bo.look(&json!({"in": "teas"}));
    assert!(seen["problem"].is_string());
    let home = server.ask("GET", "/api/home", &[("Cookie", &bo.1)], b"").is(200);
    assert!(home.text().contains("collection.views"), "nothing hides behind this name");
    assert_eq!((&seen["views"][0]["layout"], &seen["saw"]), (&json!("table"), &json!(3)));
}

/// Scenario: page-editing: A property is changed
#[test]
fn a_page_moves_to_another_group() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let server = folder.serve();
    teas(&server, &key);
    let (ana, bo) = (Person::new(&server, &key), Person::new(&server, &bo));
    let change =
        |name: &str, was: Value, now: Value| json!({"key": "teas/zhu", "name": name, "was": was, "now": now});
    let path = "/api/page/field";
    bo.post(path, &change("kind", json!("green"), json!("black"))).refused(403, "forbidden");
    let moved = ana.post(path, &change("kind", json!("green"), json!("black"))).is(200).json();
    assert_eq!((&moved["version"], &moved["fields"]["kind"]), (&json!(2), &json!("black")));
    assert_eq!(text(&server, &key, "teas/zhu"), (GREEN.replace("green #", "black #"), 2));
    // Someone else changed the same value. Another field does not matter.
    let refused = ana.post(path, &change("kind", json!("green"), json!("white"))).is(409).json();
    assert_eq!((&refused["code"], &refused["now"]), (&json!("both"), &json!("black")));
    assert_eq!(
        ana.post(path, &change("kind", json!("green"), json!("black"))).is(200).json()["version"],
        2,
        "it is so"
    );
    ana.post(path, &change("left", json!("90"), Value::Null)).is(200);
    ana.post(path, &change("tags", Value::Null, json!(["a", "b"]))).is(200);
    let wanted = GREEN
        .replace("green #", "black #")
        .replace("left: 90", "left:")
        .replace("{a: 1}\r\n", "{a: 1}\r\ntags: [a, b]\r\n");
    assert_eq!(text(&server, &key, "teas/zhu"), (wanted, 4));
    ana.post(path, &change("raw", json!({"as_is": "{a: 1}"}), json!("x"))).refused(400, "invalid");
    ana.post(path, &change("left", Value::Null, json!("a\nb"))).refused(400, "invalid");
    let mut other = change("kind", Value::Null, json!("x"));
    other["key"] = json!("teas/none");
    ana.post(path, &other).refused(404, "not_found");
    other["key"] = json!("teas/collection.views");
    ana.post(path, &other).refused(400, "invalid");
}

/// Scenario: page-editing: A page in the trash
///
/// A page in the trash is in no list. Its address still says what became of it, and a person can bring it back.
#[test]
fn a_page_in_the_trash_is_in_no_list_and_comes_back() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let server = folder.serve();
    teas(&server, &key);
    let (ana, bo) = (Person::new(&server, &key), Person::new(&server, &bo));
    let get = |path: &str| server.ask("GET", path, &[("Cookie", &ana.1)], b"").is(200);
    let trash = |saw: u64| {
        let artifact = json!({"title": "Zhu", "body": {"markdown": GREEN}, "trashed": true});
        let pages = json!([{"key": "teas/zhu", "saw": saw, "artifact": {"_artifact": artifact}}]);
        server.post(&key, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    };
    let lists = ["/api/pages?in=teas", "/api/pages/find?words=mild", "/api/home"];
    for path in lists {
        assert!(get(path).text().contains("teas/zhu"), "{path}");
    }
    trash(1);
    for path in lists {
        assert!(!get(path).text().contains("teas/zhu"), "{path}");
    }
    assert_eq!(ana.look(&json!({"in": "teas"}))["total"], 3);
    let page = get("/api/page?key=teas/zhu").json();
    assert_eq!((&page["trashed"], &page["version"]), (&json!(true), &json!(2)));
    assert_eq!(
        get("/api/page?key=teas/zhu&version=1").json()["trashed"],
        true,
        "an old version is no way around it"
    );
    // Nobody changes it there without noticing.
    let end = json!({"key": "teas/zhu", "saw": 2, "left": [{"node": {"type": "horizontalRule"}}]});
    ana.post("/api/page/save", &end).refused(409, "trashed");
    let field = json!({"key": "teas/zhu", "name": "kind", "was": "green", "now": "black"});
    ana.post("/api/page/field", &field).refused(409, "trashed");
    let back = json!({"key": "teas/zhu", "saw": 2});
    bo.post("/api/page/back", &back).refused(403, "forbidden");
    ana.post("/api/page/back", &json!({"key": "teas/zhu", "saw": 1})).refused(409, "conflict");
    let page = ana.post("/api/page/back", &back).is(200).json();
    assert_eq!((&page["trashed"], &page["version"]), (&json!(false), &json!(3)));
    assert_eq!(text(&server, &key, "teas/zhu"), (GREEN.to_owned(), 3), "not one byte differs");
    assert_eq!(ana.look(&json!({"in": "teas"}))["total"], 4);
    ana.post("/api/page/back", &json!({"key": "teas/zhu", "saw": 3})).refused(400, "invalid");
    ana.post("/api/page/back", &json!({"key": "teas/none", "saw": 1})).refused(404, "not_found");
    // And there by hand.
    let again = json!({"key": "teas/zhu", "saw": 3});
    bo.post("/api/page/trash", &again).refused(403, "forbidden");
    ana.post("/api/page/trash", &back).refused(409, "conflict");
    ana.post("/api/page/trash", &json!({"key": "sys/tasks/none", "saw": 1})).refused(400, "invalid");
    let page = ana.post("/api/page/trash", &again).is(200).json();
    assert_eq!((&page["trashed"], &page["version"]), (&json!(true), &json!(4)));
    assert_eq!(text(&server, &key, "teas/zhu"), (GREEN.to_owned(), 4), "not one byte differs");
    ana.post("/api/page/trash", &json!({"key": "teas/zhu", "saw": 4})).refused(400, "invalid");
}

/// The title stands in each row already. Once anyone saved a view, it is theirs.
#[test]
fn a_property_that_repeats_the_title_is_hidden_at_first() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    for name in ["Ash", "Birch"] {
        let words = format!("---\nname: {name}\nheight: 7\n---\n");
        let page = json!({"_artifact": {"title": name, "body": {"markdown": words}}});
        let place = format!("trees/{}", name.to_lowercase());
        server.write(&key, &place, &page, "proposed").is(200);
    }
    let ana = Person::new(&server, &key);
    let seen = ana.look(&json!({"in": "trees"}));
    assert_eq!((&seen["view"]["hide"], &seen["views"][0]["hide"]), (&json!(["name"]), &json!(["name"])));
    assert_eq!(seen["groups"][0]["rows"][0]["fields"], json!({"height": "7"}), "{seen}");
    assert_eq!(seen["columns"].as_array().unwrap().len(), 2, "it can be shown again: {seen}");
    let views = json!({"views": [{"name": "All", "layout": "table"}]});
    ana.post("/api/collection/save", &json!({"in": "trees", "views": views})).is(200);
    let seen = ana.look(&json!({"in": "trees"}));
    assert_eq!(seen["groups"][0]["rows"][0]["fields"]["name"], "Ash", "{seen}");
}

/// Scenario: page-editing: A table is wider than the window
#[test]
fn a_column_without_a_value_says_so() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let pages = [
        page("teas/green", "Green", "---\ntaste: mild\ntags:\nmore: []\n---\n"),
        page("teas/black", "Black", "---\ntags:\n---\n"),
    ];
    server.post(&key, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    let seen = Person::new(&server, &key).look(&json!({"in": "teas"}));
    let empty: Vec<&Value> = seen["columns"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["empty"] == true)
        .map(|one| &one["name"])
        .collect();
    assert_eq!((seen["columns"].as_array().unwrap().len(), empty), (3, vec![&json!("tags"), &json!("more")]));
}

/// Scenario: page-editing: A value repeats across a folder
#[test]
fn a_page_knows_which_of_its_values_repeat_in_its_folder() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let push = |name: &str, text: &str| {
        server.post(&key, "/v1/team/push", &json!({"artifacts": [page(name, "Tea", text)]})).is(200);
    };
    for (at, status) in ["for sale", "for sale", "sold out", "sold out"].iter().enumerate() {
        let text =
            format!("---\nstatus: {status}\nnote: only number {at}\nleft: 3\ntags: [red, early]\n---\nx");
        push(&format!("teas/t{at}"), &text);
    }
    let ana = Person::new(&server, &key);
    let repeats =
        |name: &str| {
            let list =
                ana.0.ask("GET", &format!("/api/page?key={name}"), &[("Cookie", &ana.1)], b"").is(200).json()
                    ["properties"]["list"]
                    .clone();
            let names = list.as_array().unwrap().iter().filter(|one| one["choice"] == true);
            names.map(|one| one["name"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
        };
    assert_eq!(repeats("teas/t0"), ["status", "tags"], "a number and words of their own are no choice");
    let kinds = json!({"views": [{"name": "All", "layout": "table"}], "kinds": {"status": "words"}});
    ana.post("/api/collection/save", &json!({"in": "teas", "saw": null, "views": kinds})).is(200);
    assert_eq!(repeats("teas/t0"), ["tags"], "a person said that it is no choice");
}
