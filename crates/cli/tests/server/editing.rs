//! Opening and saving a page in the editor of the web app.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;

struct Person<'a>(&'a Server, String);

impl<'a> Person<'a> {
    fn new(server: &'a Server, key: &str) -> Self {
        Self(server, sign_in(server, key))
    }

    fn open(&self, query: &str) -> Answer {
        self.0.ask("GET", &format!("/api/page?{query}"), &[("Cookie", &self.1)], b"")
    }

    fn save(&self, saw: Option<u64>, left: &Value) -> Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        let body = json!({"key": "teas/green", "saw": saw, "left": left});
        self.0.ask("POST", "/api/page/save", &headers, body.to_string().as_bytes())
    }
}

const PAGE: &str = "---\nprice:  3.20 # euros\n---\n# Green\n\n* _mild_\n* light\n\n<!-- mine -->\n\nEnd\n";

fn paragraph(words: &str) -> Value {
    json!({"type": "paragraph", "content": [{"type": "text", "text": words}]})
}

/// A page from a file outside, with its fields and a source. The login that keeps the folder brings it, by a rule that a
/// person approved.
fn made(folder: &Folder, server: &Server) {
    let keeper = folder.key("acme", "agents/admin", "work").1;
    let lead = folder.key("acme", "people/lead", "approve").1;
    let rule = json!({"_folder": {"kept_by": "agents/admin", "parts": [{"path": "Teas", "to": "teas", "files": 1}]}});
    server.write(&keeper, "sys/folders/shop", &rule, "proposed").is(200);
    let yes = json!({"key": "sys/folders/shop", "saw": 1, "act": "approve", "text": ""});
    server.post(&lead, "/v1/team/review", &yes).is(200);
    let hash = "a".repeat(64);
    let artifact = json!({"title": "Green tea", "body": {"markdown": PAGE},
        "from_file": {"folder": "sys/folders/shop", "path": "Teas/Green tea.md", "sha256": hash}});
    let push = json!({"artifacts": [{"key": "teas/green", "artifact": {"_artifact": artifact}}]});
    server.post(&keeper, "/v1/team/push", &push).is(200);
}

fn stored(server: &Server, key: &str) -> Value {
    let found =
        server.post(key, "/v1/store/get", &json!({"keys": ["teas/green"], "at": "latest"})).is(200).json();
    found["records"][0].clone()
}

fn text(record: &Value) -> &str {
    record["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap()
}

/// Scenario: page-editing: A page is opened and saved
#[test]
fn a_page_that_nobody_changed_is_not_written() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    made(&folder, &server);
    let ana = Person::new(&server, &key);
    let page = ana.open("key=teas/green").is(200).json();
    assert_eq!(
        (&page["title"], &page["version"], &page["newest"]),
        (&json!("Green tea"), &json!(1), &json!(1))
    );
    let parts = page["doc"]["content"].as_array().unwrap();
    assert_eq!(parts.len(), 5);
    let same: Vec<Value> = (0..5).map(|number| json!({"same": number})).collect();
    let anew: Vec<Value> =
        parts.iter().enumerate().map(|(was, node)| json!({"was": was, "node": node})).collect();
    for left in [same, anew] {
        let saved = ana.save(Some(1), &json!(left)).is(200).json();
        assert_eq!((&saved["version"], &saved["written"]), (&json!(1), &json!(false)));
    }
    assert_eq!(stored(&server, &key)["version"], 1);
}

#[test]
fn a_change_writes_only_its_part_and_keeps_the_rest_of_the_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    made(&folder, &server);
    let ana = Person::new(&server, &key);
    let left =
        json!([{"same": 0}, {"same": 1}, {"same": 2}, {"same": 3}, {"was": 4, "node": paragraph("The end")}]);
    let saved = ana.save(Some(1), &left).is(200).json();
    assert_eq!(
        (&saved["version"], &saved["written"], &saved["joined"]),
        (&json!(2), &json!(true), &json!(false))
    );
    let now = stored(&server, &key);
    assert_eq!(text(&now), PAGE.replace("End", "The end"));
    assert_eq!(now["fact"]["value"]["_artifact"]["title"], "Green tea");
    let from = json!({"folder": "sys/folders/shop", "path": "Teas/Green tea.md", "sha256": "a".repeat(64)});
    assert_eq!(now["fact"]["value"]["_artifact"]["from_file"], from, "exactly as it was");
    assert!(
        now["author"].to_string().contains("people/ana") || now["by"].to_string().contains("people/ana"),
        "{now}"
    );
    // The first version is still there to read.
    let old = ana.open("key=teas/green&version=1").is(200).json();
    assert_eq!((&old["version"], &old["newest"]), (&json!(1), &json!(2)));
    assert_eq!(old["doc"]["content"][4], paragraph("End"));
}

/// Scenario: page-editing: Someone was faster
#[test]
fn two_people_who_opened_the_same_version_lose_nothing() {
    let folder = Folder::new();
    let one = folder.key("acme", "people/ana", "work").1;
    let two = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    made(&folder, &server);
    let (ana, bo) = (Person::new(&server, &one), Person::new(&server, &two));
    let end = |words: &str| json!([{"same": 0}, {"same": 1}, {"same": 2}, {"same": 3}, {"was": 4, "node": paragraph(words)}]);
    ana.save(Some(1), &end("Ana was here")).is(200);
    // Another part: both changes are in the page.
    let more = json!([{"same": 0}, {"same": 1}, {"node": paragraph("From Bo")}, {"same": 2}, {"same": 3}, {"same": 4}]);
    let saved = bo.save(Some(1), &more).is(200).json();
    assert_eq!((&saved["version"], &saved["joined"]), (&json!(3), &json!(true)));
    let both = PAGE.replace("* _mild_", "From Bo\n\n* _mild_").replace("End", "Ana was here");
    assert_eq!(text(&stored(&server, &one)), both);
    assert_eq!(saved["doc"]["content"][2], paragraph("From Bo"), "the page as it is now comes back");
    // The same part: nothing is written, and Bo sees both.
    let refused = bo.save(Some(1), &end("Bo was here"));
    assert_eq!(refused.status, 409);
    let refused = refused.json();
    assert_eq!((&refused["code"], &refused["newest"]), (&json!("both"), &json!(3)));
    assert_eq!(
        refused["clashes"],
        json!([{"before": "End", "mine": "Bo was here", "theirs": "Ana was here"}])
    );
    assert_eq!(stored(&server, &one)["version"], 3);
}

#[test]
fn many_who_save_at_once_all_get_in() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    made(&folder, &server);
    let ana = Person::new(&server, &key);
    std::thread::scope(|scope| {
        for number in 0..8 {
            let ana = &ana;
            scope.spawn(move || {
                let mut left: Vec<Value> = (0..5).map(|number| json!({"same": number})).collect();
                left.insert(2, json!({"node": paragraph(&format!("Line {number}"))}));
                ana.save(Some(1), &json!(left)).is(200);
            });
        }
    });
    let now = stored(&server, &key);
    (0..8).for_each(|number| assert!(text(&now).contains(&format!("Line {number}\n")), "{now}"));
}

#[test]
fn a_new_page_begins_empty() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Person::new(&server, &key);
    ana.open("key=teas/green").refused(404, "not_found");
    let saved = ana.save(None, &json!([{"node": paragraph("Mild")}])).is(200).json();
    assert_eq!((&saved["version"], &saved["title"]), (&json!(1), &json!("teas/green")));
    assert_eq!(text(&stored(&server, &key)), "Mild\n");
    // Someone else made it first. Then it is no new page any more.
    ana.save(None, &json!([{"node": paragraph("Strong")}])).refused(409, "exists");
}

/// The app makes a page from its title alone, and a person writes in it afterwards. The title and the text go in one save.
#[test]
fn a_page_is_made_from_its_title_and_gets_another_one_with_its_text() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/cy", "read").1;
    let server = folder.serve();
    let (ana, cy) = (Person::new(&server, &key), Person::new(&server, &reader));
    let send = |who: &Person<'_>, body: Value| {
        let origin = origin(&server.address);
        let headers = [("Cookie", who.1.as_str()), origin[0], ("Content-Type", "application/json")];
        server.ask("POST", "/api/page/save", &headers, body.to_string().as_bytes())
    };
    let new = json!({"key": "teas/green", "title": "Green tea", "left": []});
    send(&cy, new.clone()).refused(403, "forbidden");
    ana.open("key=teas/green").refused(404, "not_found");
    let made = send(&ana, new.clone()).is(200).json();
    assert_eq!((&made["version"], &made["title"]), (&json!(1), &json!("Green tea")));
    assert_eq!(ana.open("key=teas/green").is(200).json()["doc"]["content"], json!([]));
    send(&ana, new).refused(409, "exists");

    let heading = |words: &str| json!({"type": "heading", "attrs": {"level": 1}, "content": [{"type": "text", "text": words}]});
    let first = json!([{"node": heading("Green tea")}, {"node": paragraph("Mild")}]);
    send(&ana, json!({"key": "teas/green", "saw": 1, "left": first})).is(200);
    let left = json!([{"was": 0, "node": heading("Sencha")}, {"same": 1}]);
    let saved =
        send(&ana, json!({"key": "teas/green", "saw": 2, "title": "Sencha", "left": left})).is(200).json();
    assert_eq!((&saved["version"], &saved["title"]), (&json!(3), &json!("Sencha")));
    assert_eq!(text(&stored(&server, &key)), "# Sencha\n\nMild\n");
    // A title alone is a change too.
    let both = json!([{"same": 0}, {"same": 1}]);
    let saved =
        send(&ana, json!({"key": "teas/green", "saw": 3, "title": "Gyokuro", "left": both})).is(200).json();
    assert_eq!((&saved["version"], &saved["title"]), (&json!(4), &json!("Gyokuro")));

    // Two titles for one page are like two texts for one part: nothing is written, and the person chooses.
    let late = json!({"key": "teas/green", "saw": 3, "title": "Assam", "left": both});
    let refused = send(&ana, late);
    assert_eq!(refused.status, 409);
    let refused = refused.json();
    assert_eq!(refused["code"], "both", "{refused}");
    assert_eq!(
        refused["clashes"],
        json!([{"before": "Sencha", "mine": "Assam", "theirs": "Gyokuro"}]),
        "{refused}"
    );
    // The same title is no other one, and whoever gives none has nothing against theirs.
    let same = send(&ana, json!({"key": "teas/green", "saw": 3, "title": "Gyokuro", "left": both})).is(200);
    assert_eq!(same.json()["written"], false);
    send(&ana, json!({"key": "teas/green", "saw": 3, "left": both})).is(200);
    send(&ana, json!({"key": "teas/green", "saw": 4, "title": "Assam", "left": both})).is(200);
    // A program gives back the title that it read. That is no wish for the old one.
    let old = send(&ana, json!({"key": "teas/green", "saw": 4, "title": "Gyokuro", "left": both})).is(200);
    assert_eq!((&old.json()["version"], &old.json()["title"]), (&json!(5), &json!("Assam")));
}

#[test]
fn only_who_may_write_writes_and_only_here() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/cy", "read").1;
    let stranger = folder.key("beta", "people/bo", "manage").1;
    let server = folder.serve();
    made(&folder, &server);
    let end = json!([{"same": 0}]);
    let cy = Person::new(&server, &reader);
    assert_eq!(cy.open("key=teas/green").is(200).json()["writes"], false);
    cy.save(Some(1), &end).refused(403, "forbidden");
    let bo = Person::new(&server, &stranger);
    bo.open("key=teas/green").refused(404, "not_found");
    bo.save(Some(1), &end).refused(404, "not_found");
    server.ask("GET", "/api/page?key=teas/green", &[], b"").refused(401, "no_key");
    // A page elsewhere cannot make the browser of Ana save something.
    let ana = Person::new(&server, &key);
    let body = json!({"key": "teas/green", "saw": 1, "left": end}).to_string();
    let elsewhere = [("Cookie", ana.1.as_str()), ("Origin", "https://evil.example")];
    assert_eq!(server.ask("POST", "/api/page/save", &elsewhere, body.as_bytes()).status, 403);
    let refused = ana.save(Some(1), &json!([{"node": {"type": "script"}}]));
    assert!(refused.text().contains("`script`"), "{}", refused.text());
    refused.refused(400, "invalid");
    ana.save(Some(7), &end).refused(400, "invalid");
    // A draft waits for a yes, and nobody changes it on the way.
    let draft = json!({"key": "sys/drafts/may/1", "left": [{"node": paragraph("Mine")}]}).to_string();
    let headers = [("Cookie", ana.1.as_str()), origin(&server.address)[0]];
    let refused = server.ask("POST", "/api/page/save", &headers, draft.as_bytes());
    assert!(refused.text().contains("no page"), "{}", refused.text());
    refused.refused(400, "invalid");
    assert_eq!(stored(&server, &key)["version"], 1);
}

fn page(server: &Server, key: &str, name: &str, title: &str, words: &str) {
    let artifact = json!({"_artifact": {"title": title, "body": {"markdown": words}}});
    let push = json!({"artifacts": [{"key": name, "artifact": artifact}]});
    server.post(key, "/v1/team/push", &push).is(200);
}

impl Person<'_> {
    fn get(&self, path: &str) -> Value {
        self.0.ask("GET", path, &[("Cookie", &self.1)], b"").is(200).json()
    }
}

/// The names in one place, with how many pages are below each and what it is called.
fn listed(found: &Value) -> Vec<(String, String, u64)> {
    let text = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    let all = found["places"].as_array().unwrap().iter();
    all.map(|one| (text(&one["key"]), text(&one["page"]["title"]), one["below"].as_u64().unwrap())).collect()
}

#[test]
fn pages_are_listed_place_by_place() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let lead = folder.key("acme", "people/cy", "manage").1;
    let stranger = folder.key("beta", "people/bo", "manage").1;
    let server = folder.serve();
    let ana = Person::new(&server, &key);
    // A person who opens a blank workspace in the app finds its handbook and Start here there, once.
    let row = |key: &str, title: &str, below| (key.to_owned(), title.to_owned(), below);
    assert_eq!(listed(&ana.get("/api/pages")), [row("handbook", "-", 3), row("start-here", "Start here", 0)]);
    page(&server, &key, "teas/green", "Green tea", "Mild");
    page(&server, &key, "teas/black/assam", "Assam", "Strong");
    page(&server, &key, "teas", "Our teas", "All of them");
    page(&server, &key, "teapots", "Teapots", "Round");
    page(&server, &key, "teas-old", "Old teas", "Gone");
    server.write(&key, "teas/count", &json!(3), "proposed").is(200);
    let first = [
        row("handbook", "-", 3),
        row("start-here", "Start here", 0),
        row("teapots", "Teapots", 0),
        row("teas", "Our teas", 2),
        row("teas-old", "Old teas", 0),
    ];
    assert_eq!(listed(&ana.get("/api/pages")), first);
    let below = ana.get("/api/pages?in=teas");
    assert_eq!(
        listed(&below),
        [row("teas/black", "-", 1), row("teas/green", "Green tea", 0)],
        "a fact is no page"
    );
    assert_eq!(below["places"][1]["page"]["opens"], true);
    // A new title is there at once, and what is set aside is gone.
    let left = json!({"key": "teas/green", "saw": 1, "title": "Sencha", "left": [{"same": 0}]});
    let headers = [("Cookie", ana.1.as_str()), origin(&server.address)[0]];
    server.ask("POST", "/api/page/save", &headers, left.to_string().as_bytes()).is(200);
    assert_eq!(listed(&ana.get("/api/pages?in=teas"))[1], row("teas/green", "Sencha", 0));
    let aside = json!({"writes": [{"key": "teas/green", "fact": {"value": stored(&server, &key)["fact"]["value"], "kind": "observed",
        "status": "superseded"}}], "expected": [{"key": "teas/green", "version": 2}]});
    server.post(&lead, "/v1/store/commit", &aside).is(200);
    assert_eq!(listed(&ana.get("/api/pages?in=teas")), [row("teas/black", "-", 1)]);
    // Another workspace is another wall.
    let bo = Person::new(&server, &stranger);
    assert_eq!(
        listed(&bo.get("/api/pages")),
        [row("handbook", "-", 3), row("start-here", "Start here", 0)],
        "only the starter pages of its own workspace"
    );
    assert_eq!(bo.get("/api/pages/find?words=tea")["total"], 0);
}

#[test]
fn a_long_place_comes_in_parts() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let all: Vec<Value> = (0..230)
        .map(|at| json!({"key": format!("notes/n{at:03}"), "artifact": {"_artifact": {"title": "N", "body": {"markdown": "x"}}}}))
        .collect();
    for part in all.chunks(50) {
        server.post(&key, "/v1/team/push", &json!({"artifacts": part})).is(200);
    }
    let ana = Person::new(&server, &key);
    let first = ana.get("/api/pages?in=notes");
    assert_eq!((listed(&first).len(), &first["total"]), (200, &json!(230)));
    let last = &listed(&first)[199].0;
    let rest = ana.get(&format!("/api/pages?in=notes&after={last}"));
    assert_eq!(listed(&rest).len(), 30);
    assert_eq!(listed(&rest)[0].0, "notes/n200");
}

#[test]
fn a_page_is_found_by_its_title_its_name_and_its_words() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    page(&server, &key, "teas/green", "Green tea", "# Taste\n\n- Mild, with *a hint* of GRASS.\n");
    page(&server, &key, "notes/grass", "Lawn", "Cut it");
    page(&server, &key, "garden", "Grass and trees", "Tall");
    let ana = Person::new(&server, &key);
    let names = |words: &str| {
        let found = ana.get(&format!("/api/pages/find?words={words}"));
        let all =
            found["found"].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned());
        (all.collect::<Vec<_>>(), found["found"][0]["line"].clone())
    };
    assert_eq!(names("grass").0, ["garden", "notes/grass", "teas/green"], "title, then name, then words");
    assert_eq!(names("hint+MILD"), (vec!["teas/green".into()], json!("Mild, with *a hint* of GRASS.")));
    assert_eq!(names("hint+lawn").0, Vec::<String>::new(), "all words are in one page");
    assert_eq!(names("+").0, Vec::<String>::new());
}

/// Scenario: keyboard: A task and an agent are found
#[test]
fn a_task_is_found_by_its_title() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    page(&server, &key, "teas/green", "Green tea", "Mild");
    let give = |name: &str, title: &str, goal: &str| {
        let task = json!({"name": name, "title": title, "goal": goal});
        server.post(&key, "/v1/do/task.assign", &json!({"tasks": [task]})).is(200);
    };
    give("green", "Order green tea", "Ten boxes");
    give("pots", "Wash the pots", "All that is green too");
    let ana = Person::new(&server, &key);
    let titles = |words: &str| {
        let found = ana.get(&format!("/api/pages/find?words={words}"));
        let tasks = found["tasks"].as_array().cloned().unwrap_or_default();
        let titles: Vec<String> = tasks.iter().map(|one| one["title"].as_str().unwrap().to_owned()).collect();
        (titles, found["total"].clone())
    };
    assert_eq!(titles("green"), (vec!["Order green tea".to_owned()], json!(1)), "a task is no page");
    assert_eq!(titles("tea+ORDER").0, ["Order green tea"]);
    assert_eq!(titles("boxes").0, Vec::<String>::new(), "only the title counts");
    assert_eq!(titles("+").0, Vec::<String>::new());
}

/// As the command `find` does: many people type without accents, and some programs send a letter and its accent apart.
#[test]
fn a_page_is_found_without_its_accents() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    page(&server, &key, "teas/one", "Trà xanh", "Vị rất ĐẬM\n\nPha với nước nóng");
    page(&server, &key, "teas/two", "Coffee", "Strong");
    let ana = Person::new(&server, &key);
    let apart = "%C4%91a%CC%A3%CC%82m";
    for words in ["%C4%91%E1%BA%ADm", "dam", "DAM", apart, "tra+dam"] {
        let found = ana.get(&format!("/api/pages/find?words={words}"));
        assert_eq!((&found["total"], &found["found"][0]["key"]), (&json!(1), &json!("teas/one")), "{words}");
        assert_eq!(found["found"][0]["line"], "Vị rất ĐẬM", "{words}");
        let words =
            words.replace('+', " ").replace("%C4%91%E1%BA%ADm", "đậm").replace(apart, "đa\u{323}\u{302}m");
        let origin = origin(&server.address);
        let headers = [("Cookie", ana.1.as_str()), origin[0], ("Content-Type", "application/json")];
        let body = json!({"in": "teas", "words": words}).to_string();
        let shown = server.ask("POST", "/api/collection", &headers, body.as_bytes()).is(200).json();
        assert_eq!(shown["total"], 1, "{words}: {shown}");
    }
}

/// Scenario: page-editing: No page has the name
#[test]
fn a_link_says_where_it_leads_in_this_space_and_nothing_of_others() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let stranger = folder.key("beta", "people/bo", "work").1;
    let server = folder.serve();
    let text = "See [[Black]], [[Black#Brew|this]], [x](black.md), [[Readme]], [[Lost]], [[Secret plan]], [[Draft]], \
                [[sys/tasks/1]], [y](lost.md), [z](../run.py), ![[Black]] and [o](https://example.com).\n";
    page(&server, &key, "teas/green", "Green", text);
    page(&server, &key, "teas/black", "Black tea", "Strong");
    page(&server, &key, "a/readme", "A", "A");
    page(&server, &key, "b/readme", "B", "B");
    page(&server, &stranger, "teas/secret-plan", "Secret plan", "Mine");
    let ana = Person::new(&server, &key);
    let opened = ana.open("key=teas/green").is(200).json();
    let black =
        |heading: Value| json!({"to": "teas/black", "title": "Black tea", "opens": true, "heading": heading});
    let none = json!({"to": null, "many": 0});
    let right = json!({
        "[[Black]]": black(Value::Null), "[[Black#Brew|this]]": black("Brew".into()), "black.md": black(Value::Null),
        "[[Readme]]": {"to": null, "many": 2, "name": "Readme"}, "[[Lost]]": none, "[[Secret plan]]": none, "[[Draft]]": none,
        "[[sys/tasks/1]]": none, "lost.md": none,
    });
    assert_eq!(opened["links"], right);
    // The table stands beside the page, so nothing of it can get into the text.
    let same = ana.save(Some(1), &json!([{"same": 0}])).is(200).json();
    assert_eq!((&same["written"], &same["links"]), (&json!(false), &right));
    // What was there changes, and so does where the link leads.
    page(&server, &key, "teas/lost", "Lost", "Found");
    assert_eq!(ana.open("key=teas/green").json()["links"]["[[Lost]]"]["to"], "teas/lost");
    let headers = [("Cookie", ana.1.as_str()), origin(&server.address)[0]];
    let gone = json!({"key": "teas/lost", "saw": 1}).to_string();
    server.ask("POST", "/api/page/trash", &headers, gone.as_bytes()).is(200);
    assert_eq!(ana.open("key=teas/green").json()["links"], right);
    // A page with another title gives its old name back.
    page(&server, &key, "farms/one", "Lost", "x");
    assert_eq!(ana.open("key=teas/green").json()["links"]["[[Lost]]"]["to"], "farms/one");
    let title = json!({"key": "farms/one", "saw": 1, "title": "Hill", "left": [{"same": 0}]}).to_string();
    let headers = [headers[0], headers[1], ("Content-Type", "application/json")];
    server.ask("POST", "/api/page/save", &headers, title.as_bytes()).is(200);
    assert_eq!(ana.open("key=teas/green").json()["links"], right);
}

/// All pages have one name, which is the worst that a space can have.
#[test]
#[ignore = "it only measures, and takes half a minute"]
fn links_among_5000_pages() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let push = |name: String, text: String| json!({"key": name, "artifact": {"_artifact": {"title": "Readme", "body": {"markdown": text}}}});
    let all: Vec<Value> = (0..5_000).map(|at| push(format!("n{at}/readme"), "x".into())).collect();
    for part in all.chunks(250) {
        server.post(&key, "/v1/team/push", &json!({"artifacts": part})).is(200);
    }
    let near: String = (0..2_000).map(|at| format!("[[n{at}/readme]] ")).collect();
    let same: String = (0..2_000).map(|at| format!("[[readme|{at}]] ")).collect();
    let few: String = (0..100).map(|at| format!("[[n{at}/readme]] ")).collect();
    let texts =
        [("none", "x".repeat(20_000)), ("100 links", few), ("2,000 paths", near), ("2,000 unclear", same)];
    for (at, (_, text)) in texts.iter().enumerate() {
        server
            .post(&key, "/v1/team/push", &json!({"artifacts": [push(format!("p{at}"), text.clone())]}))
            .is(200);
    }
    let ana = Person::new(&server, &key);
    ana.get("/api/pages");
    for (at, (what, _)) in texts.iter().enumerate() {
        let mut took: Vec<u128> = (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                ana.open(&format!("key=p{at}")).is(200);
                start.elapsed().as_millis()
            })
            .collect();
        took.sort_unstable();
        println!("{what}: {} ms", took[2]);
    }
}

#[test]
fn the_history_shows_what_one_person_did_at_once_as_one() {
    let folder = Folder::new();
    let one = folder.key("acme", "people/ana", "work").1;
    let two = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    made(&folder, &server);
    let (ana, bo) = (Person::new(&server, &one), Person::new(&server, &two));
    let end = |words: &str| json!([{"same": 0}, {"same": 1}, {"same": 2}, {"same": 3}, {"was": 4, "node": paragraph(words)}]);
    ana.save(Some(1), &end("One")).is(200);
    ana.save(Some(2), &end("One more")).is(200);
    bo.save(Some(3), &end("Two")).is(200);
    let history = ana.open("key=teas/green").is(200).json()["history"].clone();
    let short: Vec<_> =
        history.as_array().unwrap().iter().map(|one| (one["version"].clone(), one["from"].clone())).collect();
    assert_eq!(short, [(json!(4), json!(4)), (json!(3), json!(2)), (json!(1), json!(1))]);
    assert!(history[0]["by"].to_string().contains("people/bo"), "{history}");
}

/// Scenario: page-editing: A person reads the properties of a page
#[test]
fn the_properties_of_a_page_are_a_list() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    page(&server, &key, "suppliers/stonecrop", "Stonecrop Nursery", "Seeds");
    let text = "---\nstock_g: 340 # counted\ntags: [red, early]\nsupplier: \"[[Stonecrop Nursery]]\"\nsize:\n  a: 1\n---\nDark.\n";
    page(&server, &key, "teas/krim", "Black Krim", text);
    page(&server, &key, "teas/plain", "Plain", "No fields.");
    let ana = Person::new(&server, &key);
    let seen = ana.open("key=teas/krim").is(200).json();
    let list = json!([
        {"name": "stock_g", "held": "340"}, {"name": "tags", "held": ["red", "early"], "choice": true},
        {"name": "supplier", "held": "[[Stonecrop Nursery]]"}, {"name": "size", "held": {"as_is": "a: 1"}}
    ]);
    let mut properties = seen["properties"].clone();
    for one in properties["list"].as_array_mut().unwrap() {
        let wrote = one["by"].take();
        assert_eq!((&wrote["person"], one["at"].take().is_string()), (&json!("people/ana"), true));
        one.as_object_mut().unwrap().retain(|_, held| !held.is_null());
    }
    assert_eq!(properties, json!({"list": list, "beside": ["stock_g: 340 # counted"]}));
    assert_eq!(seen["links"]["[[Stonecrop Nursery]]"]["to"], "suppliers/stonecrop");
    let none = ana.open("key=teas/plain").is(200).json();
    assert_eq!(none["properties"], json!({"list": [], "beside": []}));
}

/// Scenario: page-editing: A folder has a name with capitals and spaces
#[test]
fn a_folder_is_called_as_the_person_wrote_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let keeper = folder.key("acme", "agents/admin", "work").1;
    let lead = folder.key("acme", "people/lead", "approve").1;
    let parts = json!([{"path": "How We Work", "to": "how-we-work", "files": 1}, {"path": "Teas", "to": "shop/goods", "files": 1}]);
    server
        .write(
            &keeper,
            "sys/folders/shop",
            &json!({"_folder": {"kept_by": "agents/admin", "parts": parts}}),
            "proposed",
        )
        .is(200);
    server
        .post(
            &lead,
            "/v1/team/review",
            &json!({"key": "sys/folders/shop", "saw": 1, "act": "approve", "text": ""}),
        )
        .is(200);
    let bring = |key: &str, path: &str| {
        let artifact = json!({"title": "T", "body": {"markdown": "x"}, "from_file": {"folder": "sys/folders/shop", "path": path, "sha256": "a".repeat(64)}});
        server
            .post(
                &keeper,
                "/v1/team/push",
                &json!({"artifacts": [{"key": key, "artifact": {"_artifact": artifact}}]}),
            )
            .is(200);
    };
    bring("how-we-work/old-rules/a", "How We Work/Old Rules/A.md");
    bring("shop/goods/green", "Teas/Green.md");
    page(&server, &key, "price-lists/spring", "Spring", "x");
    let ana = Person::new(&server, &key);
    let written = |place: &str| -> Vec<Value> {
        let found = ana.get(&format!("/api/pages?in={place}"));
        found["places"].as_array().unwrap().iter().map(|one| one["written"].clone()).collect()
    };
    let of_nobody = Value::Null;
    assert_eq!(written(""), [json!("How We Work"), of_nobody.clone(), of_nobody.clone()]);
    assert_eq!(written("how-we-work"), [json!("Old Rules")]);
    // The rule gave this place another name than the folder has, so nobody wrote it.
    assert_eq!(written("shop"), [of_nobody]);
}

/// Scenario: page-editing: A page has a face
#[test]
fn a_list_tells_what_a_page_looks_like() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    page(&server, &key, "teas/green", "Green", "---\nicon: \"🍵\"\n---\nx");
    page(&server, &key, "teas/many", "Many", "---\nicon: [a, b]\n---\nx");
    let table = json!({"title": "Prices", "body": {"table": {"columns": ["a"], "rows": [["1"]]}}});
    let write = json!([{"key": "teas/prices", "saw": null, "artifact": {"_artifact": table}}]);
    server.post(&key, "/v1/team/push", &json!({"artifacts": write})).is(200);
    let places = Person::new(&server, &key).get("/api/pages?in=teas")["places"].clone();
    let faces: Vec<_> =
        places.as_array().unwrap().iter().map(|one| (&one["page"]["icon"], &one["page"]["table"])).collect();
    assert_eq!(
        faces,
        [(&json!("🍵"), &Value::Null), (&Value::Null, &Value::Null), (&Value::Null, &json!(true))]
    );
}
