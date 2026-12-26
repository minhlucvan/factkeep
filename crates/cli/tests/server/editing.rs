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

/// A page from a file outside, with its fields and a source.
fn made(server: &Server, key: &str) {
    let hash = "a".repeat(64);
    let artifact = json!({"title": "Green tea", "body": {"markdown": PAGE},
        "from_file": {"folder": "shop", "path": "Teas/Green tea.md", "sha256": hash}});
    let push = json!({"artifacts": [{"key": "teas/green", "artifact": {"_artifact": artifact}}]});
    server.post(key, "/v1/team/push", &push).is(200);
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
    made(&server, &key);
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
    made(&server, &key);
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
    assert_eq!(now["fact"]["value"]["_artifact"]["from_file"]["path"], "Teas/Green tea.md");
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
    made(&server, &one);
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
    made(&server, &key);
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

#[test]
fn only_who_may_write_writes_and_only_here() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/cy", "read").1;
    let stranger = folder.key("beta", "people/bo", "manage").1;
    let server = folder.serve();
    made(&server, &key);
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
    assert_eq!(stored(&server, &key)["version"], 1);
}
