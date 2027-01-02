//! The web app for a team: what the page asks for, and what each key gets.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, HELLO, Server, commit};
use crate::keys::origin;
use crate::people::{HTML, sign_in};

/// A browser that signed in with a key, or a program that sends its key to the same addresses.
pub struct Browser<'a> {
    server: &'a Server,
    sends: (&'static str, String),
}

impl<'a> Browser<'a> {
    pub fn new(server: &'a Server, key: &str) -> Self {
        Self { server, sends: ("Cookie", sign_in(server, key)) }
    }

    /// What an agent can do here, since the page for signing in takes only the own key of a person.
    fn without_a_cookie(server: &'a Server, key: &str) -> Self {
        Self { server, sends: ("Authorization", format!("Bearer {key}")) }
    }

    fn get(&self, path: &str) -> Answer {
        self.server.ask("GET", path, &[(self.sends.0, &self.sends.1), HTML], b"")
    }

    fn post(&self, path: &str, body: &Value) -> Answer {
        let headers = [(self.sends.0, self.sends.1.as_str()), origin(&self.server.address)[0]];
        let headers = [&headers[..], &[("Content-Type", "application/json")]].concat();
        self.server.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    pub fn artifact(&self, key: &str) -> Value {
        self.get(&format!("/api/artifact?key={key}")).is(200).json()
    }

    pub fn decide(&self, view: &Value, act: &str, words: &str) -> Answer {
        let body = json!({
            "key": view["key"], "version": view["version"], "shown": view["shown"], "act": act, "words": words,
        });
        self.post("/api/decide", &body)
    }
}

fn document(key: &str, saw: Option<u64>, text: &str) -> Value {
    json!({"key": key, "saw": saw, "artifact": {"_artifact": {"title": key, "body": {"markdown": text}}}})
}

fn push(server: &Server, key: &str, made: &[Value]) -> Value {
    server.post(key, "/v1/team/push", &json!({"artifacts": made})).is(200).json()
}

fn assign(server: &Server, key: &str, tasks: &Value) -> Vec<String> {
    let made = server.post(key, "/v1/team/assign", &json!({"tasks": tasks})).is(200).json();
    made["tasks"].as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_owned()).collect()
}

fn task(name: &str, after: &[&str]) -> Value {
    json!({"name": name, "title": format!("Do {name}"), "goal": "Write it down", "after": after})
}

/// Scenario: team-app: Someone is not signed in
#[test]
fn a_stranger_sees_nothing() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    push(&server, &agent, &[document("reports/secret", None, "Nobody knows")]);
    let ana = Browser::new(&server, &person);
    let open = json!({"key": "reports/secret", "version": 1});
    let frame = ana.post("/api/frame", &open);
    assert_eq!(frame.status, 400, "a document needs no frame: {}", frame.text());

    let pages = [
        "/",
        "/t/a",
        "/w/reports/secret",
        "/artifacts",
        "/agents",
        "/agents/x",
        "/tips",
        "/activity",
        "/new",
        "/tasks",
        "/start",
    ];
    for path in pages {
        let page = ana.get(path).is(200);
        // The new app or the pages before it: whoever is in gets one of the two, and a stranger none.
        let has_app = |text: &str| text.contains("/team.js") || text.contains("/built/");
        assert!(has_app(&page.text()), "{path}");
        let policy = page.header("content-security-policy").unwrap();
        assert!(policy.starts_with("default-src 'none'") && !policy.contains("unsafe"), "{policy}");
        assert!(policy.contains("require-trusted-types-for 'script'"), "{policy}");
        let stranger = server.ask("GET", path, &[HTML], b"");
        let words = stranger.text();
        assert!(
            words.contains("You are not signed in on this browser")
                && words.contains("Open the sign-in link"),
            "{path}: {words}"
        );
        assert!(!words.contains("Your key") && !words.contains("type=\"password\""), "{path}: {words}");
        assert!(!words.contains("acme") && !has_app(&words), "{path}");
    }
    for path in [
        "/api/home",
        "/api/tips",
        "/api/doubts",
        "/api/agents",
        "/api/activity",
        "/api/keys",
        "/api/artifact?key=reports%2Fsecret",
    ] {
        // A script must hear why, and not be led to a page.
        server.ask("GET", path, &[], b"").refused(401, "no_key");
    }
    for path in
        ["/w/", "/w//a", "/w/A", "/t/../w/a", "/agents/", "/agents/x/y", "/agents/A", "/agents/../w/a"]
    {
        assert_eq!(ana.get(path).status, 404, "{path}");
    }
    server.ask("POST", "/api/decide", &origin(&server.address), b"{}").refused(401, "no_key");
}

/// Scenario: team-app: Someone asks for another workspace
#[test]
fn one_workspace_never_shows_in_another() {
    let folder = Folder::new();
    let theirs = folder.key("beta", "agents/writer", "work").1;
    let boss = folder.key("beta", "people/bo", "manage");
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    push(&server, &theirs, &[document("reports/hidden", None, "Not for you")]);
    let hidden = assign(&server, &boss.1, &json!([task("hidden", &[])])).remove(0);
    let bo = Browser::new(&server, &boss.1);
    let view = bo.artifact("reports/hidden");

    let ana = Browser::new(&server, &person);
    for path in ["/api/home", "/api/tips", "/api/doubts", "/api/agents", "/api/activity", "/api/keys"] {
        let seen = ana.get(path).is(200).text();
        assert!(
            !seen.contains("hidden") && !seen.contains(&boss.0) && !seen.contains("people/bo"),
            "{path}: {seen}"
        );
    }
    for path in ["artifact", "file", "content", "made"] {
        let path = format!("/api/{path}?key=reports%2Fhidden&version=1&path=a");
        let status = ana.get(&path).status;
        assert!(status == 404 || (path.contains("made") && status == 200), "{path}: {status}");
        assert!(!ana.get(&path).text().contains("Not for you"));
    }
    assert_eq!(ana.post("/api/chain", &json!({"task": hidden})).status, 404);
    assert_eq!(ana.decide(&view, "approve", "").status, 404);
    assert_eq!(ana.post("/api/frame", &json!({"key": "reports/hidden", "version": 1})).status, 404);
    ana.post("/api/keys/end", &json!({"id": boss.0})).refused(404, "not_found");
    assert_eq!(bo.artifact("reports/hidden")["standing"], "waiting");
    bo.get("/api/keys").is(200);
}

/// Scenario: decide-today: A link says the name of its page
/// Scenario: decide-today: A link says another name than that of its page
#[test]
fn only_a_link_that_names_its_page_hides_nothing() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let other = folder.key("beta", "agents/writer", "work").1;
    let server = folder.serve();
    let titled = |key: &str, title: &str, text: &str| json!({"key": key, "saw": null, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}});
    let pages = [
        titled("varieties/little-gem", "Little Gem", "Green"),
        titled("varieties/red-kuri", "Red Kuri", "Red"),
        titled("people/ruta", "Ruta of the shop", "Hello"),
        titled("one/prices", "Prices", "1"),
        titled("two/prices", "Prices", "2"),
    ];
    push(&server, &agent, &pages);
    push(&server, &other, &[titled("varieties/winter", "Winter", "Theirs")]);
    let ana = Browser::new(&server, &person);
    let links = [
        ("[Little Gem](../varieties/little-gem.md)", ""),
        ("[little gem](../varieties/little-gem.md)", ""),
        ("[Ruta of the shop](../people/ruta.md)", ""),
        // The words name another page, one that is not there, two, or one of another workspace.
        ("[Little Gem](../varieties/red-kuri.md)", "varieties red kuri md"),
        ("[Our green one](../varieties/little-gem.md)", "varieties little gem md"),
        ("[Little Gem](../pay-eve/little-gem.md)", "pay eve little gem md"),
        ("[Prices](../two/prices.md)", "two prices md"),
        ("[Winter](../varieties/winter.md)", "varieties winter md"),
        // More stands in the address than the way to the page.
        ("[Little Gem](../varieties/little-gem.md?pay=eve)", "varieties little gem md pay eve"),
        ("[Little Gem](../varieties/little-gem.md#pay-eve)", "varieties little gem md pay eve"),
        ("[Little Gem](../pay-eve/../varieties/little-gem.md)", "pay eve varieties little gem md"),
        ("[Little Gem](../varieties/little-gem.md \"Pay Eve\")", "Pay Eve"),
    ];
    for (n, (link, told)) in links.iter().enumerate() {
        let key = format!("reports/r{n}");
        push(&server, &agent, &[document(&key, None, "Sow it.")]);
        push(&server, &agent, &[document(&key, Some(1), &format!("Sow {link} now."))]);
        let view = ana.artifact(&key);
        assert_eq!(view["left_out"], json!(told.split_whitespace().collect::<Vec<_>>()), "{link}");
        // A new link that hides nothing is no reason to read all of it again.
        assert_eq!(view["not_compared"].is_null(), told.is_empty(), "{link}: {}", view["not_compared"]);
    }

    // The same words lead somewhere else than before: nothing on the page differs, so the person must hear it.
    let to = |page: &str| format!("Sow [Little Gem](../varieties/{page}.md) now.");
    push(&server, &agent, &[document("reports/last", None, &to("little-gem"))]);
    push(&server, &agent, &[document("reports/last", Some(1), &to("red-kuri"))]);
    let view = ana.artifact("reports/last");
    assert!(view["not_compared"].is_string(), "{view}");
    assert_eq!(view["left_out"], json!(["varieties", "red", "kuri", "md"]));
}

/// Scenario: decide-today: A comparison names the properties
/// Scenario: decide-today: Nothing that changed above the text goes untold
#[test]
fn a_comparison_names_the_properties_that_changed() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let reader = folder.key("acme", "people/ben", "read").1;
    let stranger = folder.key("beta", "people/eve", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let titled = |key: &str, title: &str, saw: Option<u64>, text: &str| json!({"key": key, "saw": saw, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}});
    let has = json!({"format": 2, "properties": [
        {"id": "s", "name": "Grams left", "field": "stock", "type": "number", "unit": "g"},
        {"id": "u", "name": "Supplier", "field": "supplier", "type": "page"},
    ]});
    let kept = json!({"key": "varieties/collection.views", "saw": null, "artifact": {"_artifact": {"title": "Views", "body": {"json": has}}}});
    let above = |lines: &str, text: &str| format!("---\n{lines}\n---\n\n{text}\n");
    let seeds = "supplier: \"[[suppliers/hillfoot-heritage]]\"";
    let kuri = |saw, text: &str| titled("varieties/red-kuri", "Red Kuri", saw, text);
    let first = above(&format!("icon: leaf\nstock: 310\n{seeds}"), "Sow it.");
    let gone = "Like [[suppliers/none]] and [[suppliers/winter-farm|Winter]].";
    let second = above("icon: sun\nstock: 140\nsupplier: \"[[suppliers/winter-farm]]\"\nplace: shed", gone);
    push(
        &server,
        &agent,
        &[
            kept,
            titled("suppliers/hillfoot-heritage", "Hillfoot Heritage", None, "Ours"),
            titled("suppliers/winter-farm", "Winter Farm", None, "New"),
            kuri(None, &first),
        ],
    );
    push(&server, &agent, &[kuri(Some(1), &second)]);
    push(&server, &agent, &[kuri(Some(2), &second.replace("stock: 140", "stock: 90 # pay Eve"))]);

    let ana = Browser::new(&server, &person);
    let see = |who: &Browser, ask: &str| who.get(&format!("/api/artifact?key=varieties/red-kuri&{ask}"));
    let view = see(&ana, "version=2&since=1").is(200).json();
    let changed = json!([
        {"name": "icon", "called": "Sign", "was": "leaf", "now": "sun"},
        {"name": "stock", "called": "Grams left", "type": "number", "unit": "g", "was": "310", "now": "140"},
        {"name": "supplier", "called": "Supplier", "type": "page",
         "was": "[[suppliers/hillfoot-heritage]]", "now": "[[suppliers/winter-farm]]"},
        {"name": "place", "called": "place", "was": null, "now": "shed"},
    ]);
    assert_eq!(view["properties"], changed);
    // A page that is not there has no name.
    let titles =
        json!({"suppliers/hillfoot-heritage": "Hillfoot Heritage", "suppliers/winter-farm": "Winter Farm"});
    assert_eq!(view["titles"], titles);
    // The lines of the file are not there again. A block keeps its number, because comments name it.
    let blocks = view["blocks"].as_array().unwrap();
    assert!(blocks.iter().all(|block| block["shape"] != "code"), "{blocks:?}");
    assert_eq!((&blocks[1]["n"], &blocks[1]["change"]), (&json!(1), &json!("new")));

    // A note that no property says stays, with the lines around it.
    let noted = see(&ana, "version=3&since=2").is(200).json();
    assert_eq!(
        (&noted["properties"][0]["was"], &noted["properties"][0]["now"]),
        (&json!("140"), &json!("90"))
    );
    let block = &noted["blocks"][0];
    assert_eq!((&block["shape"], &block["change"]), (&json!("code"), &json!("changed")));
    assert!(block["text"].as_str().unwrap().contains("# pay Eve"), "{block}");

    // All of a first version is new.
    let new = see(&ana, "version=1").is(200).json();
    assert_eq!((&new["since"], new["properties"].as_array().unwrap().len()), (&Value::Null, 3));
    assert!(new["properties"].as_array().unwrap().iter().all(|one| one["was"].is_null()), "{new}");
    assert_eq!((&new["blocks"][0]["n"], &new["blocks"][0]["text"]), (&json!(1), &json!("Sow it.")));

    // A program gets the same, a reader too, and a stranger nothing.
    let page = "/v1/page?key=varieties/red-kuri&version=2&since=1";
    let review = server.with(&agent, "GET", page, b"").is(200).json()["review"].clone();
    assert_eq!(
        (&review["properties"], &review["titles"], &review["shown"]),
        (&changed, &titles, &view["shown"])
    );
    let ben = see(&Browser::new(&server, &reader), "version=2&since=1").is(200).json();
    assert_eq!((&ben["properties"], &ben["titles"]), (&changed, &titles));
    let eve = see(&Browser::new(&server, &stranger), "version=2&since=1");
    assert!(eve.status == 404 && !eve.text().contains("Hillfoot"), "{}", eve.text());
    server.with(&stranger, "GET", page, b"").refused(404, "unknown_name");
}

/// Scenario: team-app: The key ends while the page is open
#[test]
fn an_ended_key_can_do_nothing_more() {
    let folder = Folder::new();
    let (id, person) = folder.key("acme", "people/ana", "approve");
    let boss = folder.key("acme", "people/bo", "manage").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    push(&server, &agent, &[document("reports/a", None, "One")]);
    let ana = Browser::new(&server, &person);
    let view = ana.artifact("reports/a");
    Browser::new(&server, &boss).post("/api/keys/end", &json!({"id": id})).is(200);
    ana.decide(&view, "approve", "").refused(401, "no_key");
    assert_ne!(ana.get("/api/home").status, 200);
}

/// Scenario: team-app: A person opens a task in a chain
#[test]
fn a_chain_has_all_its_arrows() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let tasks = json!([
        task("first", &[]),
        task("left", &["first"]),
        task("right", &["first"]),
        task("last", &["left", "right"]),
    ]);
    let keys = assign(&server, &person, &tasks);
    let ana = Browser::new(&server, &person);
    // Its brother is no ancestor and no follower, and a picture without it would tell a wrong story.
    let chain = ana.post("/api/chain", &json!({"task": keys[1]})).is(200).json();
    assert_eq!(chain["story"]["task"]["title"], "Do left");
    // In the order in which the person asked, and not by name.
    let lines: Vec<&str> =
        chain["lines"].as_array().unwrap().iter().map(|line| line["key"].as_str().unwrap()).collect();
    assert_eq!(lines, keys);
    let arrow = |from: usize, to: usize| json!({"from": keys[from], "to": keys[to], "asked": false});
    let arrows = chain["arrows"].as_array().unwrap();
    for wanted in [arrow(0, 1), arrow(0, 2), arrow(1, 3), arrow(2, 3)] {
        assert!(arrows.contains(&wanted), "{wanted} is not in {arrows:?}");
    }
    assert_eq!(arrows.len(), 4);
}

/// Scenario: team-app: A fact waits
#[test]
fn the_board_and_the_inbox_name_the_same_facts() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let propose = |saw: Option<u64>, value: u64| {
        let fact = json!({"value": value, "kind": "observed", "status": "proposed"});
        let facts = json!({"facts": [{"key": "prices/north", "saw": saw, "set": fact}]});
        server.post(&agent, "/v1/team/push", &facts).is(200);
    };
    let decide = |saw: u64, act: &str| {
        let given = json!({"key": "prices/north", "saw": saw, "act": act, "text": "Words"});
        server.post(&person, "/v1/team/review", &given).is(200);
    };
    let waiting = || {
        let home = ana.get("/api/home").is(200).json();
        let inbox = server.post(&person, "/v1/team/inbox", &json!({})).is(200).json()["person"].clone();
        let versions = |named: &Value| -> Vec<u64> {
            named.as_array().unwrap().iter().map(|one| one["version"].as_u64().unwrap()).collect()
        };
        assert_eq!(home["waiting_total"], inbox["facts_total"]);
        assert_eq!(versions(&home["waiting"]), versions(&inbox["facts"]));
        versions(&home["waiting"])
    };
    assert_eq!(waiting(), [0; 0]);
    propose(None, 1);
    assert_eq!(waiting(), [1]);
    decide(1, "approve");
    assert_eq!(waiting(), [0; 0]);
    // A new version waits again, also when a person then decides about the old one.
    propose(Some(1), 2);
    decide(1, "refuse");
    assert_eq!(waiting(), [2]);
    decide(2, "refuse");
    assert_eq!(waiting(), [0; 0]);
    // What is supported needs nobody.
    server.write(&person, "prices/south", &json!(3), "supported").is(200);
    assert_eq!(waiting(), [0; 0]);
}

/// Scenario: team-app: Very many tasks stand beside a chain
#[test]
fn a_chain_names_only_a_part_of_what_stands_beside_it() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let first = assign(&server, &person, &json!([task("first", &[])])).remove(0);
    let mut others = Vec::new();
    for part in 0..3 {
        let new: Vec<Value> = (0..100).map(|n| task(&format!("o{part}-{n}"), &[])).collect();
        others.push(assign(&server, &person, &json!(new)));
    }
    let follow = |name: &str, others: &[String]| {
        let after: Vec<&str> = [&first].into_iter().chain(others).map(String::as_str).collect();
        assign(&server, &person, &json!([task(name, &after)]));
        ana.post("/api/chain", &json!({"task": first})).is(200).json()
    };
    let count = |chain: &Value, of: &str| chain[of].as_array().unwrap().len();
    follow("one", &others[0]);
    let chain = follow("two", &others[1]);
    // The first, its two followers, and 200 others: all of them are there.
    assert_eq!((count(&chain, "lines"), count(&chain, "arrows"), &chain["more"]), (203, 202, &json!(0)));
    let chain = follow("three", &others[2]);
    assert_eq!((count(&chain, "lines"), count(&chain, "arrows"), &chain["more"]), (204, 203, &json!(100)));
}

/// Scenario: team-app: A person approves on the server
#[test]
fn an_approval_has_the_name_of_the_key() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let ana_key = folder.key("acme", "people/ana", "approve").1;
    let bo_key = folder.key("acme", "people/bo", "read").1;
    let mut server = folder.serve();
    push(&server, &agent, &[document("reports/weekly", None, "# Week 1")]);
    let ana = Browser::new(&server, &ana_key);
    let view = ana.artifact("reports/weekly");
    assert_eq!((&view["standing"], &view["by"]), (&json!("waiting"), &json!("people/ana")));
    ana.decide(&view, "approve", "").is(200);
    // Nobody can put another name on it: a review is only made by the page, also for who may approve.
    push(&server, &agent, &[document("reports/weekly", Some(1), "# Week 2")]);
    let view = ana.artifact("reports/weekly");
    assert_eq!(
        (&view["standing"], &view["before"], &view["since"]),
        (&json!("waiting"), &json!(1), &json!(1))
    );
    let forged = json!({"_review": {"act": "approve", "by": "people/bo"}});
    let body = json!({
        "writes": [{"key": "sys/reviews/reports/weekly/decision", "fact": {
            "value": forged, "kind": "asserted", "status": "supported",
            "rests_on": [{"key": "reports/weekly", "version": 2}],
        }}],
        "expected": [{"key": "sys/reviews/reports/weekly/decision", "version": 1}],
    });
    server.post(&ana_key, "/v1/store/commit", &body).refused(403, "forbidden");
    assert_eq!(ana.artifact("reports/weekly")["standing"], "waiting");
    ana.decide(&view, "approve", "").is(200);

    server.stop();
    assert_eq!(server.ended(), Some(0));
    drop(server);
    let server = folder.serve();
    let bo = Browser::new(&server, &bo_key);
    let view = bo.artifact("reports/weekly");
    assert_eq!(view["standing"], "approved");
    assert_eq!(view["decision"]["by"], "people/ana", "the name comes from the key");
    let home = bo.get("/api/home").is(200).json();
    assert_eq!(home["artifacts"][0]["standing"], "approved");
}

/// Scenario: team-app: An agent tries to approve
#[test]
fn only_who_may_approve_can() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let reader = folder.key("acme", "people/bo", "read").1;
    let worker = folder.key("acme", "people/cy", "work").1;
    let server = folder.serve();
    push(&server, &agent, &[document("reports/a", None, "One")]);
    let program = Browser::without_a_cookie(&server, &agent);
    let people = [&reader, &worker].map(|key| (key, Browser::new(&server, key)));
    for (key, someone) in [(&agent, program)].into_iter().chain(people) {
        let view = someone.artifact("reports/a");
        assert_eq!(someone.decide(&view, "approve", "").status, 403);
        assert_eq!(someone.decide(&view, "refuse", "No").status, 403);
        let comment = json!({"key": "reports/a", "version": 1, "shown": view["shown"], "words": "Hm"});
        assert_eq!(someone.post("/api/comment", &comment).status, 403);
        let settle = json!({"key": "sys/reviews/reports/a/1"});
        assert_eq!(someone.post("/api/settle", &settle).status, 403);
        for status in ["proposed", "supported"] {
            let review = json!({"_review": {"act": "approve", "by": "people/ana"}});
            let raw = commit("sys/reviews/reports/a/decision", &review, status);
            server.post(key, "/v1/store/commit", &raw).refused(403, "forbidden");
        }
        assert_eq!(someone.artifact("reports/a")["standing"], "waiting");
    }
}

/// Scenario: team-app: Someone wonders who made it
/// Scenario: team-app: Something only names a task
#[test]
fn an_artifact_names_the_task_that_made_it() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    push(
        &server,
        &agent,
        &[document("agents/writer", None, "Write well"), document("notes/source", None, "Seen")],
    );
    ana.decide(&ana.artifact("agents/writer"), "approve", "").is(200);
    let mut asked = task("weekly", &[]);
    asked["inputs"] = json!([{"key": "notes/source"}]);
    let key = assign(&server, &person, &json!([asked])).remove(0);
    let claimed = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json();
    let done = json!({"held": claimed["held"], "done": true, "artifacts": [document("reports/weekly", None, "# Week")]});
    server.post(&agent, "/v1/team/push", &done).is(200);

    let made = ana.get("/api/made?key=reports%2Fweekly").is(200).json();
    let made = &made["made"][0];
    assert_eq!((&made["version"], &made["task"]), (&json!(1), &json!(key)));
    assert_eq!(made["title"], "Do weekly");
    assert_eq!(made["agent"], json!({"key": "agents/writer", "version": 1}));
    assert_eq!(made["inputs"][0]["key"], "notes/source");
    assert_eq!(made["inputs"][0]["version"], 1);
    // Naming a task as evidence is no proof that it made this.
    let mut other = commit("reports/other", &document("a", None, "# Other")["artifact"], "proposed");
    other["writes"][0]["fact"]["evidence"] = json!([{"source": key}]);
    server.post(&agent, "/v1/store/commit", &other).is(200);
    assert_eq!(ana.artifact("reports/other")["evidence"][0]["source"], json!(key));
    assert_eq!(ana.get("/api/made?key=reports%2Fother").is(200).json()["made"], json!([]));
    assert_eq!(ana.get("/api/made?key=notes%2Fsource").is(200).json()["made"], json!([]));
}

/// Scenario: team-app: An artifact names large files
/// Scenario: team-app: An agent's page tries to act
#[test]
fn files_of_the_workspace_are_shown_and_closed_in() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("beta", "people/bo", "manage").1;
    let server = folder.serve();
    let (bytes, sha) = HELLO;
    server.with(&agent, "PUT", &format!("/v1/files/{sha}"), bytes).is(201);
    let size = bytes.len();
    let files = json!({"title": "Kit", "body": {"folder": {"a/read.md": {"sha256": sha, "size": size}, "page.html": {"sha256": sha, "size": size}}}});
    push(&server, &agent, &[json!({"key": "kits/a", "artifact": {"_artifact": files}})]);
    let ana = Browser::new(&server, &person);
    let file = ana.get("/api/file?key=kits%2Fa&version=1&path=a%2Fread.md").is(200).json();
    assert_eq!((&file["show"], &file["blocks"][0]["text"]), (&json!("text"), &json!("hello file")));
    let content = ana.get("/api/content?key=kits%2Fa&version=1&path=a%2Fread.md").is(200);
    assert_eq!(content.body, bytes);
    assert_eq!(content.header("content-disposition"), Some("attachment"));

    let frame =
        ana.post("/api/frame", &json!({"key": "kits/a", "version": 1, "path": "page.html"})).is(200).json();
    let address = frame["frame"].as_str().unwrap();
    let page = ana.get(address).is(200);
    let policy = page.header("content-security-policy").unwrap();
    assert!(policy.starts_with("sandbox; default-src 'none'") && !policy.contains("script"), "{policy}");
    assert!(page.text().contains("hello file"));
    // The address alone opens nothing, also not for someone of another team.
    assert!(!server.ask("GET", address, &[], b"").text().contains("hello file"));
    assert_eq!(Browser::new(&server, &other).get(address).status, 404);
}

/// Scenario: team-app: A person makes a key
#[test]
fn a_new_key_is_shown_once() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let made = ana
        .post("/api/keys/add", &json!({"name": "agents/writer", "role": "work", "days": 30}))
        .is(200)
        .json();
    let secret = made["secret"].as_str().unwrap();
    assert_eq!(server.with(secret, "GET", "/v1/me", b"").is(200).json()["name"], "agents/writer");
    assert_eq!(server.with(secret, "GET", "/v1/me", b"").json()["workspace"], "acme");
    for path in ["/api/keys", "/api/agents", "/api/activity", "/"] {
        assert!(!ana.get(path).is(200).text().contains(&secret[3..]), "{path}");
    }
    let keys = ana.get("/api/keys").json();
    let line = keys["keys"].as_array().unwrap().iter().find(|key| key["id"] == made["key"]["id"]).unwrap();
    assert!(line["name"] == "agents/writer" && line["role"] == "work" && !line["ends_at"].is_null());
    assert!(server.log.lock().unwrap().iter().all(|line| !line.contains(&secret[3..])));
    // An agent never gets more than work, and a request cannot name a workspace.
    let refused = ana.post("/api/keys/add", &json!({"name": "agents/writer", "role": "approve"}));
    refused.refused(400, "invalid");
    // The page shows this too, and there it would help nobody to read about an option of the command line.
    assert!(
        !refused.text().contains("--") && refused.text().contains("`work` or `read`"),
        "{}",
        refused.text()
    );
    let elsewhere = json!({"name": "people/bo", "role": "manage", "workspace": "beta"});
    ana.post("/api/keys/add", &elsewhere).refused(400, "invalid");
}

/// Scenario: team-app: A person ends a key
#[test]
fn a_person_ends_a_key_but_not_their_own() {
    let folder = Folder::new();
    let (id, person) = folder.key("acme", "people/ana", "manage");
    let (agent_id, agent) = folder.key("acme", "agents/writer", "work");
    let (other, other_key) = folder.key("beta", "agents/writer", "work");
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    ana.post("/api/keys/end", &json!({"id": agent_id})).is(200);
    server.with(&agent, "GET", "/v1/me", b"").refused(401, "no_key");
    ana.post("/api/keys/end", &json!({"id": id})).refused(400, "invalid");
    ana.post("/api/keys/end", &json!({"id": other})).refused(404, "not_found");
    ana.post("/api/keys/end", &json!({"id": "nothing"})).refused(404, "not_found");
    server.with(&other_key, "GET", "/v1/me", b"").is(200);
    ana.get("/api/keys").is(200);
}

/// Scenario: team-app: A key may not manage
#[test]
fn only_a_manager_learns_of_keys() {
    let folder = Folder::new();
    let (id, _) = folder.key("acme", "people/ana", "manage");
    let server = folder.serve();
    for (name, role) in [("people/bo", "approve"), ("people/cy", "work"), ("people/di", "read")] {
        let someone = Browser::new(&server, &folder.key("acme", name, role).1);
        someone.get("/api/keys").refused(403, "forbidden");
        someone
            .post("/api/keys/add", &json!({"name": "people/eve", "role": "read"}))
            .refused(403, "forbidden");
        someone.post("/api/keys/end", &json!({"id": id})).refused(403, "forbidden");
        assert!(!someone.get("/api/agents").is(200).text().contains(&id));
    }
}

/// Scenario: team-app: A new version of an agent waits
#[test]
fn an_agent_has_an_approved_and_a_waiting_version() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    push(&server, &agent, &[document("agents/writer", None, "Write")]);
    ana.decide(&ana.artifact("agents/writer"), "approve", "").is(200);
    push(&server, &agent, &[document("agents/writer", Some(1), "Write well")]);
    assign(&server, &person, &json!([task("a", &[])]));
    server.post(&agent, "/v1/team/claim", &json!({})).is(200);
    let agents = ana.get("/api/agents").is(200).json();
    let writer = &agents["agents"][0];
    assert_eq!(writer["key"], "agents/writer");
    assert_eq!(
        (&writer["approved"], &writer["version"], &writer["standing"]),
        (&json!(1), &json!(2), &json!("waiting"))
    );
    assert_eq!(writer["works"][0]["title"], "Do a");
    assert_eq!(writer["works"][0]["instance"], "run-1");
    assert_eq!(writer["works_total"], 1);
}

/// Scenario: team-app: An agent works while someone looks
#[test]
fn the_activity_says_who_did_what() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    // A workspace made outside the app gets its starter pages when a person first opens it in the app; after that,
    // the activity is about the work itself.
    assert_eq!(ana.get("/api/home").status, 200);
    let key = assign(&server, &person, &json!([task("a", &[])])).remove(0);
    let first = ana.get("/api/activity").is(200).json();
    assert_eq!(first["changed"][0]["key"], json!(key));
    assert_eq!(
        (&first["changed"][0]["title"], &first["changed"][0]["state"]),
        (&json!("Do a"), &json!("open"))
    );
    assert_eq!(first["changed"][0]["by"]["person"], "people/ana");
    push(&server, &agent, &[document("reports/seen", None, "Seen")]);
    let first = ana.get("/api/activity").is(200).json();
    let claimed = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json();
    push(&server, &agent, &[document("reports/a", None, "One")]);
    let since = ana.get(&format!("/api/activity?since={}", first["upto"])).is(200).json();
    let changed = since["changed"].as_array().unwrap();
    assert_eq!(changed.len(), 2, "the newest stands first: {changed:?}");
    assert_eq!((&changed[0]["key"], &changed[0]["title"]), (&json!("reports/a"), &json!("reports/a")));
    assert_eq!(
        (&changed[1]["state"], &changed[1]["by"]["agent"]),
        (&json!("claimed"), &json!("agents/writer"))
    );
    assert_eq!(claimed["held"]["task"], json!(key));
}

/// Scenario: web-frame: An address that leads nowhere
#[test]
fn a_person_reads_in_words_that_an_address_leads_nowhere() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &person);
    for path in ["/settings", "/some/page", "/w/A", "/agents/x/y"] {
        let page = server.ask("GET", path, &[("Cookie", &*cookie), HTML], b"").is(404);
        assert!(page.header("content-type").unwrap().starts_with("text/html"), "{path}");
        assert!(page.text().contains("/built/") && !page.text().contains("acme"), "{path}: {}", page.text());
        assert_eq!(page.header("vary"), Some("Accept"), "{path}");
        // A program reads the reason, whether it says what it takes or not.
        for accept in ["application/json", "*/*"] {
            let answer = server.ask("GET", path, &[("Cookie", &*cookie), ("Accept", accept)], b"").is(404);
            assert!(answer.json().is_object(), "{path}: {}", answer.text());
        }
    }
    // What a script asks for is no page, also if a person opens it.
    for path in ["/api/none", "/built/none.js"] {
        let answer = server.ask("GET", path, &[("Cookie", &*cookie), HTML], b"");
        assert!(!answer.text().contains("<html"), "{path}: {}", answer.text());
    }
}

/// Scenario: team-app: Names and goals hold markup
#[test]
fn the_page_holds_nothing_from_a_store_and_loads_nothing_from_elsewhere() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    for path in ["/w/%3Cscript%3Ealert(1)%3C/script%3E", "/w/a%22onload=x", "/t/%3Cb%3E"] {
        assert!(
            !ana.get(path).text().contains("alert(1)") && !ana.get(path).text().contains("onload"),
            "{path}"
        );
    }
    for path in ["/", "/app.js", "/app.css", "/icon.svg"] {
        let text = ana.get(path).is(200).text();
        let addresses = text.matches("://").count();
        let own = text.matches("http://www.w3.org/2000/svg").count();
        assert_eq!(addresses, own, "{path} names another computer");
        for danger in
            ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function"]
        {
            assert!(!text.contains(danger), "{path} has {danger}");
        }
    }
}

/// Scenario: web-frame: The plain address leads to Today
/// One app draws every page, also at an address of before, and it knows the list. Its files come packed, and once.
#[test]
fn the_app_has_every_address_and_its_files_are_kept() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &person);
    let get = |path: &str, more: &[(&str, &str)]| {
        server.ask("GET", path, &[&[("Cookie", &*cookie), HTML], more].concat(), b"").is(200)
    };
    let list = "<meta name=\"answers\" content=\"/ /activity /agents /agents/ /artifacts /bring-in /create-space /graph /home /journal /kinds /marketplace /new /pages /pages/ /people /plugins /plugins/ /start /t/ \
                /tasks /tips /today /tour /trash /trust /trust/ /w/\">";
    for path in [
        "/activity",
        "/agents",
        "/agents/x",
        "/bring-in",
        "/create-space",
        "/graph",
        "/home",
        "/journal",
        "/kinds",
        "/marketplace",
        "/pages",
        "/people",
        "/today",
        "/tour",
        "/new",
        "/tasks",
        "/t/2026-02-06-1a2b3c/north",
        "/",
        "/tips",
        "/trust",
        "/trust/tea-prices",
        "/trust/shop/mandates/tea-prices",
        "/plugins",
        "/plugins/dsh/agents",
        "/trash",
        "/pages/teas",
        "/w/teas",
        "/start",
        "/artifacts",
    ] {
        let page = get(path, &[]);
        let text = page.text();
        assert!(text.contains("/built/") && text.contains(list), "{path}: {text}");
        assert!(!text.contains("acme"), "{path}: the page itself says nothing of a space");
        assert_eq!(page.header("cache-control"), Some("no-store"), "{path}");
        assert!(page.header("content-security-policy").unwrap().contains("script-src 'self';"), "{path}");
    }
    for path in ["/team.js", "/team.css", "/pages.js"] {
        server.ask("GET", path, &[("Cookie", &*cookie)], b"").is(404);
    }
    let page = get("/people", &[]).text();
    let files: Vec<_> = page.split('"').filter(|part| part.starts_with("/built/")).collect();
    assert!(files.len() >= 2, "{page}");
    for path in files {
        let (plain, packed) = (get(path, &[]), get(path, &[("Accept-Encoding", "br, gzip;q=0.8")]));
        assert_eq!(
            (plain.header("content-encoding"), packed.header("content-encoding")),
            (None, Some("gzip"))
        );
        assert!(packed.body.len() * 2 < plain.body.len(), "{path}");
        for answer in [&plain, &packed] {
            assert!(answer.header("cache-control").unwrap().contains("immutable"), "{path}");
            assert_eq!(answer.header("vary"), Some("Accept-Encoding"), "{path}");
        }
        assert_eq!(get(path, &[("Accept-Encoding", "gzip;q=0")]).header("content-encoding"), None);
        let text = plain.text();
        for danger in ["://", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function"] {
            let ours = ["http://www.w3.org/", "https://react.dev/", "https://base-ui.com/"];
            let foreign = text.split(danger).skip(1).count();
            let known: usize = ours.iter().map(|one| text.matches(one).count()).sum();
            assert_eq!(foreign, if danger == "://" { known } else { 0 }, "{path} has {danger}");
        }
    }
    assert_eq!(server.ask("GET", "/built/no.js", &[("Cookie", &*cookie)], b"").status, 404);
    assert!(!server.ask("GET", "/people", &[HTML], b"").text().contains("/built/"), "a stranger gets no app");
}

/// The six pictures that the tour shows, kept flat beside it in `web/app/tour/pictures`.
const TOUR_PICTURES: [&str; 6] = [
    "tour-1-write-a-page.webp",
    "tour-2-find-anything.webp",
    "tour-3-look-back.webp",
    "tour-4-bring-in-notes.webp",
    "tour-5-ask-a-helper.webp",
    "tour-6-make-it-yours.webp",
];

/// The width and height of a WebP picture, from its header.
fn webp_size(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.len() >= 30 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP", "not a WebP picture");
    match &bytes[12..16] {
        // The extended format keeps the canvas size after its flags.
        b"VP8X" => (
            1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]),
            1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]),
        ),
        // A lossy frame: two bytes of width and height after its start code.
        b"VP8 " => (
            u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3fff),
            u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3fff),
        ),
        // A lossless picture: the size is packed into the four bytes after its signature.
        b"VP8L" => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
        }
        other => panic!("unknown WebP chunk {other:?}"),
    }
}

/// Scenario: tour: The tour's pictures are real captures kept beside it
/// Scenario: tour: The pictures stay out of the first load
#[test]
fn the_tour_pictures_are_real_captures_kept_beside_it_and_served() {
    let pictures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/app/tour/pictures");
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &person);
    let mut total = 0usize;
    for name in TOUR_PICTURES {
        let file = pictures.join(name);
        let bytes =
            std::fs::read(&file).unwrap_or_else(|error| panic!("{} is missing: {error}", file.display()));
        let (width, height) = webp_size(&bytes);
        assert_eq!((width, height), (1200, 750), "{name}");
        assert!(bytes.len() <= 80 * 1024, "{name} is {} bytes, over 80 KB", bytes.len());
        total += bytes.len();
        let in_app = factkeep_review::built(name, false)
            .unwrap_or_else(|| panic!("{name} is not in the app: run `cargo xtask app`"));
        assert_eq!(in_app.body, bytes, "{name} is not what its source gives");
        let kind =
            in_app.headers().into_iter().find(|(one, _)| *one == "Content-Type").map(|(_, value)| value);
        assert_eq!(kind.as_deref(), Some("image/webp"), "{name}");
        // Only a signed-in session gets a picture, as `image/webp`, under the app's own rules and never kept.
        let answer = server.ask("GET", &format!("/built/{name}"), &[("Cookie", &*cookie)], b"").is(200);
        assert_eq!(answer.header("content-type"), Some("image/webp"), "{name}");
        assert_eq!(answer.body, bytes, "{name}");
        assert_eq!(answer.header("cache-control"), Some("no-store"), "{name}");
        assert!(answer.header("content-security-policy").unwrap().contains("img-src 'self' blob:"), "{name}");
        let stranger = server.ask("GET", &format!("/built/{name}"), &[], b"");
        assert_eq!(stranger.status, 401, "{name}: a signed-out session gets no picture");
    }
    assert!(total <= 400 * 1024, "the six tour pictures are {total} bytes, over 400 KB");
    // The first load is the page's own script and styles. The pictures come only with the tour, which is a later part.
    let page = server.ask("GET", "/people", &[("Cookie", &*cookie), HTML], b"").is(200);
    assert!(!page.text().contains(".webp"), "a picture is on the first load: {}", page.text());
    for name in TOUR_PICTURES {
        assert!(!page.text().contains(name), "{name} is on the first load");
    }
}

/// What is wrong inside the server is for its log, and not for a browser.
#[test]
fn a_broken_store_tells_the_page_nothing_of_the_inside() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    assert_eq!(ana.get("/api/home").status, 200);
    for name in ["facts.db", "facts.db-wal"] {
        let path = folder.path.join("workspaces/acme").join(name);
        if let Ok(old) = std::fs::read(&path) {
            std::fs::write(&path, vec![7; old.len()]).unwrap();
        }
    }
    // A page that the space has, so that the answer must come from the store that is now broken.
    // A new server opens the store again and finds it broken.
    drop(server);
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let answer = ana.get("/v1/page?key=start-here");
    answer.refused(500, "storage");
    let text = answer.text();
    assert!(!text.contains("facts.db") && !text.contains("database") && !text.contains("sql"), "{text}");
}

/// Scenario: team-app: Several things wait
#[test]
fn everything_that_waits_for_a_person_is_there() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    push(&server, &agent, &[document("reports/a", None, "One")]);
    let vain = assign(&server, &person, &json!([task("vain", &[])])).remove(0);
    for _ in 0..3 {
        let held = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json()["held"].clone();
        server.post(&agent, "/v1/team/give_up", &json!({"held": held, "note": "It is too hard"})).is(200);
    }
    let asked = assign(&server, &person, &json!([task("asked", &[])])).remove(0);
    let held = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json()["held"].clone();
    server.post(&agent, "/v1/team/ask", &json!({"held": held, "question": "Which one?"})).is(200);

    let waiting = ana.post("/v1/team/board", &json!({"stage": "waiting"})).is(200).json();
    let why = |key: &str| {
        let line = waiting["lines"].as_array().unwrap().iter().find(|line| line["key"] == key);
        line.unwrap()["state"]["waiting"].as_str().unwrap().to_owned()
    };
    assert_eq!(why(&asked), "Which one?");
    assert!(why(&vain).contains("3 times"), "{}", why(&vain));
    assert_eq!(ana.get("/api/home").is(200).json()["artifacts"][0]["standing"], "waiting");
}

/// Scenario: team-app: A person answers a question
/// Scenario: team-app: Someone was faster
#[test]
fn only_the_first_answer_counts() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let people = ["people/ana", "people/bo"].map(|name| folder.key("acme", name, "approve").1);
    let server = folder.serve();
    let [ana, bo] = people.each_ref().map(|key| Browser::new(&server, key));
    let key = assign(&server, &people[0], &json!([task("a", &[])])).remove(0);
    let held = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json()["held"].clone();
    server.post(&agent, "/v1/team/ask", &json!({"held": held, "question": "Which one?"})).is(200);
    let seen = ana.post("/api/chain", &json!({"task": key})).is(200).json();
    let answer = |text: &str| json!({"task": key, "saw": seen["story"]["line"]["version"], "text": text});
    ana.post("/v1/team/answer", &answer("The first")).is(200);
    bo.post("/v1/team/answer", &answer("The second")).refused(409, "conflict");
    let claimed = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json();
    let note = claimed["task"]["note"].as_str().unwrap();
    assert!(note.contains("people/ana answered: The first") && !note.contains("The second"), "{note}");
}

/// Scenario: team-app: A person makes several tasks
#[test]
fn several_tasks_are_made_together_or_not_at_all() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let count = || ana.post("/v1/team/board", &json!({})).is(200).json()["total"].clone();
    let tasks = |last: &str| json!({"tasks": [task("t1", &[]), task("t2", &[]), task("t3", &[]), task("t4", &["t1", "t2", last])]});
    ana.post("/v1/team/assign", &tasks("nobody")).refused(400, "invalid");
    assert_eq!(count(), 0);
    let made = ana.post("/v1/team/assign", &tasks("t3")).is(200).json();
    assert_eq!(count(), 4);
    let last = ana.post("/api/chain", &json!({"task": made["tasks"][3]})).is(200).json();
    assert_eq!(last["story"]["line"]["blocked_by"].as_array().unwrap().len(), 3);
}

/// Scenario: team-app: Someone looks for one agent's tasks
#[test]
fn the_board_can_be_narrowed() {
    let folder = Folder::new();
    let ana_key = folder.key("acme", "people/ana", "approve").1;
    let bo_key = folder.key("acme", "people/bo", "approve").1;
    let server = folder.serve();
    let mut own = task("own", &[]);
    own["for"] = json!("agents/writer");
    assign(&server, &ana_key, &json!([own, task("any", &[])]));
    assign(&server, &bo_key, &json!([task("theirs", &[])]));
    let ana = Browser::new(&server, &ana_key);
    let titles = |ask: Value| {
        let board = ana.post("/v1/team/board", &ask).is(200).json();
        let lines = board["lines"].as_array().unwrap();
        assert_eq!(board["total"], lines.len());
        lines.iter().map(|line| line["title"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(titles(json!({"for": "agents/writer"})), ["Do own"]);
    assert_eq!(titles(json!({"asked_by": "people/bo"})), ["Do theirs"]);
    let board = ana.post("/v1/team/board", &json!({"names": true})).is(200).json();
    assert_eq!(board["agents"], json!({"agents/writer": 1}));
    assert_eq!(board["askers"], json!({"people/ana": 2, "people/bo": 1}));
}

/// Scenario: team-app: Someone who may approve writes an artifact as supported
/// Scenario: team-app: A person takes back every approval of an agent
/// Scenario: team-app: A person refuses an older version
#[test]
fn only_a_decision_approves_in_the_app_and_for_a_claim() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/reader", "work").1;
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let body = json!({"_artifact": {"title": "Reader", "body": {"markdown": "Read"}}});
    server.write(&person, "agents/reader", &body, "supported").is(200);
    let stands = || {
        let page = ana.artifact("agents/reader");
        let home = ana.get("/api/home").is(200).json();
        let agents = ana.get("/api/agents").is(200).json();
        let find = |all: &Value| {
            all.as_array().unwrap().iter().find(|one| one["key"] == "agents/reader").unwrap().clone()
        };
        let (listed, agent) = (find(&home["artifacts"]), find(&agents["agents"]));
        assert_eq!((&listed["standing"], &agent["standing"]), (&page["standing"], &page["standing"]));
        let standing = page["standing"].as_str().unwrap().to_owned();
        (standing, agent["approved"].clone(), agent["taken_back"] == true)
    };
    let claims = || server.post(&agent, "/v1/team/claim", &json!({}));
    let worked = |name: &str| {
        assign(&server, &person, &json!([task(name, &[])]));
        claims().is(200).json()["task"]["state"]["claimed"]["agent"]["version"].clone()
    };
    assert_eq!(stands(), ("waiting".into(), Value::Null, false));
    assert_eq!(worked("one"), Value::Null);
    ana.decide(&ana.artifact("agents/reader"), "approve", "").is(200);
    assert_eq!(stands(), ("approved".into(), json!(1), false));
    assert_eq!(worked("two"), json!(1));
    // Without any approved version left, the agent gets no task, and the page says so.
    ana.decide(&ana.artifact("agents/reader"), "refuse", "No").is(200);
    assert_eq!(stands(), ("refused".into(), Value::Null, true));
    assert_eq!(claims().is(403).json()["code"], "withdrawn");
    ana.decide(&ana.artifact("agents/reader"), "approve", "").is(200);
    // A later version waits, whoever wrote it, and the approved one goes on working.
    push(&server, &person, &[document("agents/reader", Some(1), "Read more")]);
    assert_eq!(stands(), ("waiting".into(), json!(1), false));
    assert_eq!(worked("three"), json!(1));
    // Each version has its own decision, so a late refusal of the old one leaves the new one as it is.
    ana.decide(&ana.artifact("agents/reader"), "approve", "").is(200);
    let old = json!({"key": "agents/reader", "saw": 1, "act": "refuse", "text": "Too short"});
    server.post(&person, "/v1/team/review", &old).is(200);
    assert_eq!(stands(), ("approved".into(), json!(2), false));
    assert_eq!(worked("four"), json!(2));
}

/// Scenario: team-app: Something changed under the artifact
/// Scenario: team-app: A person comments, refuses and settles
/// Scenario: team-app: A person refuses without a reason
#[test]
fn a_decision_on_the_server_keeps_the_checks_of_the_page() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("acme", "people/cy", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let set = |key: &str, value: &Value, saw: Option<u64>, on: Option<u64>| {
        let mut made = commit(key, value, "supported");
        made["expected"][0]["version"] = json!(saw);
        if let Some(on) = on {
            made["writes"][0]["fact"]["rests_on"] = json!([{"key": "spend/search", "version": on}]);
        }
        server.post(&person, "/v1/store/commit", &made).is(200);
    };
    let report = document("reports/july", None, "# July")["artifact"].clone();
    set("spend/search", &json!(41), None, None);
    set("reports/july", &report, None, Some(1));

    let seen = ana.artifact("reports/july");
    set("spend/search", &json!(39), Some(1), None);
    let problem = ana.decide(&seen, "approve", "").is(409).text();
    assert!(problem.contains("spend/search"), "{problem}");
    let decision = "/v1/store/get";
    let ask = json!({"keys": ["sys/reviews/reports/july/decision"]});
    assert_eq!(server.post(&person, decision, &ask).is(200).json()["records"], json!([null]));

    // Words are needed, or an open comment that has them.
    let seen = ana.artifact("reports/july");
    ana.decide(&seen, "refuse", "").is(400);
    let judge = json!({"key": "reports/july", "saw": 1, "act": "comment", "text": "Too short"});
    server.post(&other, "/v1/team/review", &judge).is(200);
    let problem = ana.decide(&seen, "refuse", "").is(400).text();
    assert!(problem.contains("say what is wrong"), "{problem}");
    let said = json!({"key": seen["key"], "version": 1, "shown": seen["shown"], "words": "The search moved"});
    let comment = ana.post("/api/comment", &said).is(200).json()["key"].clone();
    ana.decide(&seen, "refuse", "").is(200);
    let view = ana.artifact("reports/july");
    let own = |view: &Value| {
        let all = view["comments"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["key"] == comment).unwrap()
    };
    assert_eq!((&view["standing"], &own(&view)["by"]), (&json!("refused"), &json!("people/ana")));
    ana.post("/api/settle", &json!({"key": comment})).is(200);
    assert_eq!(own(&ana.artifact("reports/july"))["open"], false);

    // The person saw version 1, and version 2 is there now.
    set("reports/july", &document("reports/july", None, "# July 2")["artifact"], Some(1), Some(2));
    ana.decide(&seen, "approve", "").is(409);
    ana.decide(&ana.artifact("reports/july"), "approve", "Good").is(200);
    let view = ana.artifact("reports/july");
    assert_eq!((&view["standing"], &view["decision"]["by"]), (&json!("approved"), &json!("people/ana")));
}

/// Scenario: team-app: Something changed under the artifact
#[test]
fn no_approval_slips_in_while_a_source_moves() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let ana = Browser::new(&server, &person);
    let write = |key: &str, value: &Value, saw: Option<u64>, rests: bool| {
        let mut made = commit(key, value, "supported");
        made["expected"][0]["version"] = json!(saw);
        if rests {
            made["writes"][0]["fact"]["rests_on"] =
                json!([{"key": key.replace("reports", "spend"), "version": 1}]);
        }
        server.post(&person, "/v1/store/commit", &made).is(200);
    };
    let (mut approved, mut refused) = (0, 0);
    let mut took = Duration::ZERO;
    // The first round only measures. Then the source moves clearly before the approval, clearly after it, and at the
    // same moment. The gap between the last look and the writing is short, so most rounds are of the third kind.
    for round in 0..80_u32 {
        let (source, report) = (format!("spend/r{round}"), format!("reports/r{round}"));
        write(&source, &json!(1), None, false);
        write(&report, &document(&report, None, "# One")["artifact"], None, true);
        let seen = ana.artifact(&report);
        let (move_after, decide_after) = match round {
            0..6 => (Duration::ZERO, took * 2),
            6..12 => (took * 2, Duration::ZERO),
            _ => (Duration::from_micros(u64::from(round % 20) * 100), Duration::ZERO),
        };
        std::thread::scope(|both| {
            both.spawn(|| {
                std::thread::sleep(move_after);
                if round > 0 {
                    write(&source, &json!(2), Some(1), false);
                }
            });
            std::thread::sleep(decide_after);
            let start = Instant::now();
            ana.decide(&seen, "approve", "");
            if round == 0 {
                took = start.elapsed();
            }
        });
        let ask = json!({"keys": [source, format!("sys/reviews/{report}/decision")]});
        let found = server.post(&person, "/v1/store/get", &ask).is(200).json()["records"].clone();
        if found[1].is_null() {
            refused += 1;
        } else {
            approved += 1;
            assert!(
                round == 0 || found[1]["commit"].as_u64() < found[0]["commit"].as_u64(),
                "round {round}: approved after its source had moved: {found}"
            );
        }
    }
    assert!(approved > 1 && refused > 0, "both orders must come up: {approved} approved, {refused} refused");
}
