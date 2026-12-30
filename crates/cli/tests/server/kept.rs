//! What stays with a page when it moves: the links to it, the side of a person, and what they have seen.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server, WAIT, until_ready};
use crate::keys::origin;
use crate::people::sign_in;
use crate::reads::look;

struct World {
    folder: Folder,
    server: Server,
    ana: String,
    /// Ana at the app.
    cookie: String,
    bo: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let bo = folder.key("acme", "people/bo", "approve").1;
        let server = folder.serve();
        let cookie = sign_in(&server, &ana);
        Self { folder, server, ana, cookie, bo }
    }

    fn newest(&self, key: &str) -> Value {
        let ask = json!({"keys": [key]});
        self.server.post(&self.bo, "/v1/store/get", &ask).is(200).json()["records"][0].clone()
    }

    fn save(&self, key: &str, title: &str, text: &str) {
        let now = self.newest(key);
        let saw = (now["key"] == key).then(|| now["version"].clone());
        let page = json!({"_artifact": {"title": title, "body": {"markdown": text}}});
        // At an address that another page left, it is a new one.
        let is_new = saw.is_none() && !now.is_null();
        let mut ask = json!({
            "writes": [{"key": key, "fact": {"value": page, "kind": "asserted", "status": "proposed"}}],
            "expected": [{"key": key, "version": saw}],
        });
        if is_new {
            ask["writes"][0]["anew"] = json!(true);
        }
        self.server.post(&self.bo, "/v1/store/commit", &ask).is(200);
    }

    /// Moves these in one commit.
    fn go(&self, moves: &[(&str, &str)]) -> Answer {
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (from, to) in moves {
            let page = self.newest(from);
            writes.push(json!({"key": to, "from": from, "fact": page["fact"]}));
            expected.push(json!({"key": from, "version": page["version"]}));
            expected.push(json!({"key": to}));
        }
        let ask = json!({"writes": writes, "expected": expected});
        self.server.post(&self.bo, "/v1/store/commit", &ask)
    }

    fn app(&self, path: &str, body: &Value) -> Answer {
        let origin = origin(&self.server.address);
        let headers = [("Cookie", self.cookie.as_str()), origin[0], ("Content-Type", "application/json")];
        self.server.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    fn keep(&self, key: &str, keep: bool) {
        // It looks for the page in the lists, and says so if they are behind. Nothing is kept then, so it can be asked
        // again.
        let ask = || self.app("/api/favourites/keep", &json!({"key": key, "keep": keep}));
        until_ready(WAIT, "the favourites", ask).is(200);
    }

    fn kept(&self) -> Vec<String> {
        let found = look(&self.server, &self.ana, "favourites").is(200).json()["favourites"].clone();
        found.as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned()).collect()
    }

    fn open(&self, key: &str) -> Value {
        let path = format!("/api/page?key={key}");
        self.server.ask("GET", &path, &[("Cookie", &self.cookie)], b"").is(200).json()
    }

    fn news(&self) -> Vec<String> {
        let day = look(&self.server, &self.ana, "today").is(200).json();
        let lines = day["news"]["list"].as_array().unwrap_or_else(|| panic!("{day}")).clone();
        let mut keys: Vec<String> =
            lines.iter().map(|one| one["page"]["key"].as_str().unwrap().to_owned()).collect();
        keys.sort();
        keys
    }

    /// Stops the server, changes the file with the keys, and starts again.
    fn meanwhile(&mut self, change: &str) {
        self.server.stop();
        assert_eq!(self.server.ended(), Some(0));
        let keys = rusqlite::Connection::open(self.folder.path.join("keys.db")).unwrap();
        keys.execute_batch(change).unwrap();
        drop(keys);
        self.server = self.folder.serve();
        self.cookie = sign_in(&self.server, &self.ana);
    }
}

/// Scenario: identity: A favourite moves
/// Scenario: identity: A favourite moves out of sight
#[test]
fn a_favourite_stays_the_page_that_it_was() {
    let all = World::new();
    for name in ["first", "plan", "last"] {
        all.save(name, name, "Words");
        all.keep(name, true);
    }
    all.go(&[("plan", "archive/plan")]).is(200);
    assert_eq!(all.kept(), ["first", "archive/plan", "last"]);
    all.save("plan", "New", "Words");
    assert_eq!(all.kept(), ["first", "archive/plan", "last"], "the new page is not the one that was kept");
    // Each is kept and let go alone.
    all.keep("plan", true);
    all.keep("archive/plan", true);
    assert_eq!(all.kept(), ["first", "archive/plan", "last", "plan"]);
    all.keep("plan", false);
    assert_eq!(all.kept(), ["first", "archive/plan", "last"]);
    all.keep("plan", true);
    all.keep("archive/plan", false);
    assert_eq!(all.kept(), ["first", "last", "plan"]);
    // Something lies below the address, so what moves is the page and no folder. A folder is let go without the page.
    all.save("plan/more", "More", "Words");
    all.go(&[("plan", "next/plan")]).is(200);
    assert_eq!(all.kept(), ["first", "last", "next/plan"]);
    all.keep("plan", true);
    assert_eq!(all.kept(), ["first", "last", "next/plan", "plan"]);
    all.keep("plan", false);
    assert_eq!(all.kept(), ["first", "last", "next/plan"]);
    // What is out of sight is left out, and nothing tells where it went.
    all.go(&[("last", "hidden/last")]).is(200);
    let page = json!({"title": "last", "body": {"markdown": "Words"}, "trashed": true});
    let made = json!({"artifacts": [{"key": "hidden/last", "saw": 1, "artifact": {"_artifact": page}}]});
    all.server.post(&all.bo, "/v1/team/push", &made).is(200);
    assert_eq!(all.kept(), ["first", "next/plan"]);
    let said = look(&all.server, &all.ana, "favourites").is(200).text();
    assert!(!said.contains("last"), "{said}");
    all.keep("hidden/last", false);
}

/// A folder has no id, so its address in the lists follows it.
#[test]
fn a_folder_that_moves_as_a_whole_stays_at_the_side() {
    let all = World::new();
    for name in ["teas/a", "teas/deep/b", "teas/deep/c", "trees/a", "trees/b", "one/a"] {
        all.save(name, name, "Words");
    }
    for folder in ["teas", "teas/deep", "trees", "one"] {
        all.keep(folder, true);
    }
    // Some of a folder is not the folder.
    all.go(&[("trees/a", "woods/a")]).is(200);
    assert_eq!(all.kept(), ["teas", "teas/deep", "trees", "one"]);
    let whole =
        [("teas/a", "old/teas/a"), ("teas/deep/b", "old/teas/deep/b"), ("teas/deep/c", "old/teas/deep/c")];
    all.go(&whole).is(200);
    assert_eq!(all.kept(), ["old/teas", "old/teas/deep", "trees", "one"]);
    // It goes into one that is kept already, and stands there once.
    all.go(&[("trees/b", "one/b")]).is(200);
    assert_eq!(all.kept(), ["old/teas", "old/teas/deep", "one"]);
    all.save("trees/new", "New", "Words");
    assert_eq!(all.kept(), ["old/teas", "old/teas/deep", "one"], "the old address is not kept any more");
    // Its pages go to two places, so it is in neither.
    all.go(&[("old/teas/deep/b", "x/b"), ("old/teas/deep/c", "y/c")]).is(200);
    assert_eq!(all.kept(), ["old/teas", "one"]);
}

/// The lists can be behind, such as while they are prepared. The folder at the side follows all the same, and nobody who
/// moves something waits for them.
#[test]
fn a_folder_at_the_side_does_not_wait_for_the_lists() {
    let all = World::new();
    all.save("teas/a", "One", "Words");
    all.save("teas/thrown", "Two", "Words");
    let page = json!({"title": "Two", "body": {"markdown": "Words"}, "trashed": true});
    let made = json!({"artifacts": [{"key": "teas/thrown", "saw": 1, "artifact": {"_artifact": page}}]});
    all.server.post(&all.bo, "/v1/team/push", &made).is(200);
    all.keep("teas", true);
    assert_eq!(all.kept(), ["teas"]);
    let writer = rusqlite::Connection::open(all.folder.path.join("workspaces/acme/index.db")).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    let begun = Instant::now();
    all.go(&[("teas/a", "old/teas/a")]).is(200);
    assert!(begun.elapsed() < Duration::from_secs(1), "it waited for the lists: {:?}", begun.elapsed());
    writer.execute_batch("ROLLBACK").unwrap();
    assert_eq!(all.kept(), ["old/teas"], "what is in the trash holds no folder");
}

/// Scenario: identity: A favourite was kept before ids existed
/// Scenario: identity: The server stops while a folder moves
#[test]
fn what_an_older_program_kept_leads_on() {
    let mut all = World::new();
    for name in ["plan", "teas/a", "trees/a", "gone"] {
        all.save(name, name, "---\nstock: 1\n---\n\nWords");
    }
    all.save("plan", "plan", "---\nstock: 2\n---\n\nWords");
    assert_eq!(all.open("plan")["fields"].as_array().unwrap().len(), 1);
    // As the program before wrote it: by address, and with no list of the spaces that it has to look at.
    all.meanwhile(
        "INSERT INTO favourites VALUES ('acme', 'people/ana', 'plan', 1), ('acme', 'people/ana', 'teas', 2),
            ('acme', 'people/ana', 'trees', 3), ('acme', 'people/ana', 'nowhere', 4);
         INSERT INTO seen VALUES ('acme', 'people/ana', 'plan', 5), ('acme', 'people/ana', 'values plan', 5);
         DROP TABLE copies; DROP TABLE replaced; DROP TABLE aside; DROP TABLE task_days; DROP TABLE by_address; DROP TABLE rounds; ALTER TABLE keys DROP COLUMN raised_at; PRAGMA user_version = 7;",
    );
    assert_eq!(all.kept(), ["plan", "teas", "trees"]);
    assert_eq!(all.open("plan")["fields"], json!([]));
    all.go(&[("plan", "archive/plan"), ("teas/a", "old/teas/a")]).is(200);
    all.save("plan", "New", "Words");
    assert_eq!(all.kept(), ["archive/plan", "old/teas", "trees"]);
    assert_eq!(all.news(), ["gone", "old/teas/a", "plan", "trees/a"]);
    // It stopped after the folder moved, and before the lists said so.
    all.go(&[("trees/a", "woods/a")]).is(200);
    all.meanwhile("UPDATE favourites SET page = 'trees' WHERE page = 'woods'");
    assert_eq!(all.kept(), ["archive/plan", "old/teas"]);
    all.keep("woods", true);
    assert_eq!(all.kept(), ["archive/plan", "old/teas", "woods"]);
}

/// Scenario: identity: A page was looked at before it moved
#[test]
fn what_was_seen_goes_with_the_page() {
    let all = World::new();
    all.save("plan", "Plan", "---\nstock: 1\n---\n\nWords");
    all.save("other", "Other", "Words");
    all.save("plan", "Plan", "---\nstock: 2\n---\n\nWords");
    assert_eq!(all.news(), ["other", "plan"]);
    let upto = look(&all.server, &all.ana, "today").is(200).json()["upto"].clone();
    act(&all.server, &all.ana, "page.seen", &json!({"upto": upto, "page": "plan"})).is(200);
    assert_eq!(all.open("plan")["fields"].as_array().unwrap().len(), 1);
    all.app("/api/page/seen", &json!({"key": "plan", "upto": upto})).is(200);
    assert_eq!(all.open("plan")["fields"], json!([]));
    all.go(&[("plan", "archive/plan")]).is(200);
    assert_eq!(all.news(), ["other"], "it moved, and says what it said");
    assert_eq!(all.open("archive/plan")["fields"], json!([]));
    all.save("plan", "New", "---\nstock: 1\n---\n\nWords");
    all.save("plan", "New", "---\nstock: 2\n---\n\nWords");
    assert_eq!(all.news(), ["other", "plan"]);
    assert_eq!(all.open("plan")["fields"].as_array().unwrap().len(), 1);
    // To look at the new one says nothing of the other.
    let upto = look(&all.server, &all.ana, "today").is(200).json()["upto"].clone();
    act(&all.server, &all.ana, "page.seen", &json!({"upto": upto, "page": "plan"})).is(200);
    all.save("archive/plan", "Plan", "---\nstock: 3\n---\n\nWords");
    assert_eq!(all.news(), ["archive/plan", "other"]);
    let upto = look(&all.server, &all.ana, "today").is(200).json()["upto"].clone();
    all.app("/api/page/seen", &json!({"key": "plan", "upto": upto})).is(200);
    assert_eq!(all.open("plan")["fields"], json!([]));
    assert_eq!(all.open("archive/plan")["fields"].as_array().unwrap().len(), 1);
}

/// Scenario: identity: A link names a page that moved
/// Scenario: identity: The address has a new page
#[test]
fn a_link_in_words_leads_on() {
    let all = World::new();
    all.save("people/ana", "Ana", "Words");
    all.save("team", "Team", "---\nlead: \"[[people/ana]]\"\n---\n\nAsk [[people/ana|her]] first.");
    let yes = json!({"key": "team", "saw": 1, "act": "approve", "text": "I looked"});
    all.server.post(&all.ana, "/v1/team/review", &yes).is(200);
    let leads = |link: &str| all.open("team")["links"][link].clone();
    assert_eq!(leads("[[people/ana]]")["to"], "people/ana");
    all.go(&[("people/ana", "former/ana")]).is(200);
    for link in ["[[people/ana]]", "[[people/ana|her]]"] {
        assert_eq!(leads(link)["to"], "former/ana", "{link}");
    }
    let page = all.open("team");
    let approved = &page["approved"];
    assert_eq!(
        (&page["version"], &approved["version"], &approved["look"]),
        (&json!(1), &json!(1), &json!(false))
    );
    all.save("people/ana", "Another", "Words");
    for link in ["[[people/ana]]", "[[people/ana|her]]"] {
        let told = leads(link);
        assert_eq!((&told["to"], &told["many"]), (&json!(null), &json!(2)), "{told}");
        assert_eq!(
            told["one_of"],
            json!([{"key": "former/ana", "title": "Ana", "opens": true},
                {"key": "people/ana", "title": "Another", "opens": true}])
        );
    }
}
