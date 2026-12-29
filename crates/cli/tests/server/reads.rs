//! The described way to look at something: one address for each read, with a mark of what it answered.

use factkeep_app::{Address, AnyStore, system_clock};
use factkeep_contract::{Author, Expected, Fact, Key, Store as _, Version, Write};
use pollster::block_on;
use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server, commit, said};
use crate::playbooks::{BOOK, SCOPE, Sales};

/// Reads as a program that has a name.
pub fn look(server: &Server, key: &str, what: &str) -> Answer {
    marked(server, key, what, None)
}

/// The same with a mark from before.
fn marked(server: &Server, key: &str, what: &str, mark: Option<&str>) -> Answer {
    let bearer = format!("Bearer {key}");
    let mut headers = vec![("Authorization", bearer.as_str()), ("X-Factkeep-Instance", "run-1")];
    headers.extend(mark.map(|mark| ("If-None-Match", mark)));
    server.ask("GET", &format!("/v1/{what}"), &headers, b"")
}

fn mark(answer: &Answer) -> String {
    answer.header("etag").expect("it has no mark").to_owned()
}

fn task(name: &str) -> Value {
    json!({"name": name, "title": format!("Do {name}"), "goal": "Write it down"})
}

/// Scenario: one-interface: Nothing has changed
#[test]
fn a_read_that_brings_nothing_new_is_empty() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    act(&server, &agent, "task.assign", &json!({"tasks": [task("one")]})).is(200);
    let first = look(&server, &agent, "tasks").is(200);
    let known = mark(&first);
    // Nobody may keep an answer on a disk, whatever mark it has.
    assert_eq!(first.header("cache-control"), Some("no-store"));
    let again = marked(&server, &agent, "tasks", Some(&known)).is(304);
    assert_eq!((again.body.len(), again.header("etag")), (0, Some(&*known)));
    // As a proxy may write it, and with others beside it.
    for given in [format!("W/{known}"), format!("\"other\", {known}"), "*".into()] {
        marked(&server, &agent, "tasks", Some(&given)).is(304);
    }
    marked(&server, &agent, "tasks", Some("\"other\"")).is(200);

    act(&server, &agent, "task.assign", &json!({"tasks": [task("two")]})).is(200);
    let new = marked(&server, &agent, "tasks", Some(&known)).is(200);
    assert_eq!(new.json()["total"], 2);
    assert_ne!(mark(&new), known);
}

/// Scenario: one-interface: Someone lost the right to read
#[test]
fn a_good_mark_opens_nothing() {
    let folder = Folder::new();
    let (id, reader) = folder.key("acme", "people/guest", "read");
    let other = folder.key("beta", "people/bo", "read").1;
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let known = mark(&look(&server, &reader, "tasks").is(200));
    marked(&server, &reader, "tasks", Some(&known)).is(304);
    act(&server, &person, "task.assign", &json!({"tasks": [task("one")]})).is(200);
    let known = mark(&look(&server, &reader, "tasks").is(200));
    // Another space says nothing of whether the mark is right in this one.
    marked(&server, &other, "tasks", Some(&known)).is(200);
    said(&["server", "key", "end", &id, "--dir", folder.text()]);
    std::thread::sleep(std::time::Duration::from_secs(1));
    marked(&server, &reader, "tasks", Some(&known)).refused(401, "no_key");
    // A role that is too low is the same.
    let guest = folder.key("acme", "people/other", "read").1;
    let keys = mark(&look(&server, &person, "keys").is(200));
    marked(&server, &guest, "keys", Some(&keys)).refused(403, "forbidden");
}

/// This holds for each read that the description has, also for one that comes later.
#[test]
fn every_read_has_a_mark_and_refuses_what_it_does_not_know() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let said = server.ask("GET", "/v1/openapi.json", &[], b"").is(200).json();
    let mut looked = 0;
    for (path, route) in said["paths"].as_object().unwrap() {
        let read = &route["get"];
        if read["responses"].get("304").is_none() {
            continue;
        }
        let parameters = read["parameters"].as_array().cloned().unwrap_or_default();
        let what = path.strip_prefix("/v1/").unwrap();
        // A page is named by one of two, so neither of them alone is asked for.
        let names_a_page = parameters.iter().any(|one| one["name"] == "id");
        if !names_a_page && parameters.iter().all(|one| one["required"] == false) {
            let answer = look(&server, &person, what).is(200);
            marked(&server, &person, what, Some(&mark(&answer))).is(304);
        } else {
            look(&server, &person, what).refused(400, "invalid");
        }
        // These two are older than the table, and pass over what they do not know.
        looked += 1;
        if ["me", "spaces"].contains(&what) {
            continue;
        }
        let refused = look(&server, &person, &format!("{what}?colour=red"));
        refused.refused(400, "unknown_name");
        assert!(refused.text().contains("colour"), "{path}: {}", refused.text());
    }
    assert!(looked >= 20, "only {looked} reads are described");
}

#[test]
fn the_tasks_are_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let mut second = task("two");
    second["after"] = json!(["one"]);
    second["scope"] = json!("sales");
    let made = act(&server, &person, "task.assign", &json!({"tasks": [task("one"), second]})).is(200).json();
    let (one, two) = (made["tasks"][0].as_str().unwrap(), made["tasks"][1].as_str().unwrap());

    let inbox = look(&server, &agent, "inbox?wait=1").is(200).json();
    assert_eq!((&inbox["ready"][0]["key"], &inbox["ready_total"]), (&json!(one), &json!(1)));
    look(&server, &agent, "inbox?wait=61").refused(400, "invalid");
    look(&server, &agent, "inbox?wait=soon").refused(400, "invalid");

    // Each kind of word that can stand in an address: a choice, a number, a yes, and a place with a sign in it.
    let blocked =
        look(&server, &agent, "tasks?stage=blocked&limit=5&names=true&scope=sales%2F").is(200).json();
    assert_eq!((&blocked["total"], &blocked["lines"][0]["key"]), (&json!(1), &json!(two)));
    assert_eq!(blocked["scopes"], json!({"sales": 1}));
    look(&server, &agent, "tasks?stage=eaten").refused(400, "unknown_name");
    look(&server, &agent, "tasks?limit=1&limit=2").refused(400, "invalid");
    look(&server, &agent, "tasks?asked_by=%ff").refused(400, "invalid");
    look(&server, &agent, "tasks?asked_by=%4").refused(400, "invalid");
    assert_eq!(look(&server, &agent, "tasks?asked_by=no+one").is(200).json()["total"], 0);

    let story = look(&server, &agent, &format!("task?task={two}")).is(200).json();
    assert_eq!((&story["line"]["key"], &story["above"][0]["key"]), (&json!(two), &json!(one)));
    assert_eq!(story["arrows"], json!([{"from": one, "to": two, "asked": false}]));
    look(&server, &agent, "task?task=sys/tasks/none").refused(404, "not_found");
    // The older way says the same.
    let old = server.post(&agent, "/v1/team/task", &json!({"task": two})).is(200).json();
    assert_eq!((&story["task"], &story["steps"]), (&old["task"], &old["steps"]));
}

#[test]
fn the_runs_and_playbooks_are_read() {
    let sales = Sales::approved();
    let (server, writer) = (&sales.server, sales.writer.as_str());
    let works_on = json!({"notes": "sales/blue-cafe/notes", "offer": "sales/blue-cafe/offer"});
    let start = json!({"playbook": "win", "scope": SCOPE, "works_on": works_on});
    let run = act(server, writer, "run.start", &start).is(200).json()["run"].as_str().unwrap().to_owned();
    let runs = look(server, writer, "runs?going=true").is(200).json();
    assert_eq!(runs["runs"][0]["run"], json!(run));
    let story = look(server, writer, &format!("run?run={run}")).is(200).json();
    assert_eq!(story["steps"].as_array().unwrap().len(), 3);
    for (what, old, ask) in [
        ("playbooks".to_owned(), "playbooks", json!({})),
        (format!("playbook?key={BOOK}"), "playbook", json!({"key": BOOK})),
        (format!("run?run={run}"), "run", json!({"run": run})),
        ("tools".to_owned(), "tools", json!({})),
        ("tips".to_owned(), "tips", json!({})),
        ("beginning".to_owned(), "beginning", json!({})),
        (format!("page/questions?page={BOOK}"), "under", json!({"page": BOOK})),
    ] {
        let new = look(server, writer, &what).is(200).json();
        let old = server.post(writer, &format!("/v1/team/{old}"), &ask).is(200).json();
        for (name, value) in old.as_object().unwrap() {
            assert_eq!(new[name], *value, "{what}: {name}");
        }
    }
}

#[test]
fn the_people_and_their_keys_are_read() {
    let folder = Folder::new();
    folder.key("acme", "agents/writer", "work");
    folder.key("beta", "people/bo", "manage");
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let members = look(&server, &person, "members").is(200).json();
    assert_eq!(
        members["members"],
        json!([{"name": "agents/writer", "role": "work", "stands": "team"}, {"name": "people/ana", "role": "manage"}])
    );
    let agents = look(&server, &person, "agents").is(200).json();
    let writer = &agents["agents"][0];
    assert_eq!((&writer["agent"], &writer["by_hand"]), (&json!("agents/writer"), &json!(true)));
    let keys = look(&server, &person, "keys").is(200);
    assert_eq!(keys.json()["keys"].as_array().unwrap().len(), 2);
    assert!(!keys.text().contains("fk_") && !keys.text().contains("people/bo"), "{}", keys.text());
    let logins = look(&server, &person, "logins").is(200).json();
    assert_eq!(logins, json!({"logins": [], "agents": [], "complete": true, "upto": 0}));
    assert!(look(&server, &person, "ways").is(200).json()["ways"][0]["text"].is_string());
}

pub fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

#[test]
fn what_a_page_was_and_who_made_it_is_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    act(&server, &agent, "task.assign", &json!({"tasks": [task("one")]})).is(200);
    let held = act(&server, &agent, "task.claim", &json!({})).is(200).json()["held"].clone();
    let one = json!({"key": "notes/shop", "artifact": page("Shop", "Milk")});
    act(
        &server,
        &agent,
        "task.hand_in",
        &json!({"held": held, "artifacts": [one], "done": true, "note": "x"}),
    )
    .is(200);
    let two = json!({"key": "notes/shop", "saw": 1, "artifact": page("The shop", "Milk and bread")});
    act(&server, &agent, "task.hand_in", &json!({"artifacts": [two]})).is(200);

    let versions = look(&server, &agent, "page/versions?key=notes/shop").is(200).json();
    let line = &versions["versions"][0];
    assert_eq!(
        (&line["version"], &line["from"], &line["by"]["agent"]),
        (&json!(2), &json!(1), &json!("agents/writer"))
    );
    let made = look(&server, &agent, "page/made?key=notes%2Fshop").is(200).json();
    assert_eq!((&made["made"][0]["version"], &made["made"][0]["title"]), (&json!(1), &json!("Do one")));
    assert_eq!(made["doubted"], json!([]));

    let content = look(&server, &agent, "page/content?key=notes/shop&version=1").is(200);
    assert_eq!(content.text(), "Milk");
    // Someone else made it, so no browser may take it for a page of ours.
    assert_eq!(content.header("content-disposition"), Some("attachment"));
    marked(&server, &agent, "page/content?key=notes/shop&version=1", Some(&mark(&content))).is(304);
    let whole = look(&server, &agent, "page/content?key=notes/shop&all=true").is(200).json();
    assert_eq!(whole["value"], page("The shop", "Milk and bread"));
    for (what, status, code) in [
        ("page/versions?key=notes/none", 404, "unknown_name"),
        ("page/content?key=notes/none", 404, "unknown_name"),
        ("page/content?key=notes/shop&version=9", 404, "not_found"),
        ("page/content?key=notes/shop&path=a.txt", 400, "invalid"),
        ("page/versions?key=/", 404, "unknown_name"),
    ] {
        look(&server, &agent, what).refused(status, code);
    }
}

#[test]
fn names_and_favourites_are_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("beta", "people/bo", "work").1;
    let server = folder.serve();
    server.write(&agent, "notes/shop", &page("Shop", "Milk"), "proposed").is(200);
    let ask = json!({"keys": ["notes/shop", "notes/none", "no key/"]});
    let names = server.post(&agent, "/v1/ask/names", &ask).is(200).json();
    assert_eq!(names, json!({"names": {"notes/shop": "Shop"}}));
    assert_eq!(server.post(&other, "/v1/ask/names", &ask).is(200).json(), json!({"names": {}}));
    let many: Vec<String> = (0..101).map(|number| format!("a/{number}")).collect();
    server.post(&agent, "/v1/ask/names", &json!({"keys": many})).refused(400, "invalid");

    let favourites = look(&server, &person, "favourites").is(200).json();
    assert_eq!(favourites, json!({"favourites": [], "complete": true, "upto": 1}));
    look(&server, &agent, "favourites").refused(403, "forbidden");
    let host = format!("http://{}", server.address);
    let session = server.ask("POST", "/sign-in", &[("Origin", &host)], format!("key={person}").as_bytes());
    let cookie = session.header("set-cookie").expect("no cookie").split(';').next().unwrap().to_owned();
    let keep = json!({"key": "notes/shop", "keep": true}).to_string();
    server
        .ask("POST", "/api/favourites/keep", &[("Origin", &host), ("Cookie", &cookie)], keep.as_bytes())
        .is(200);
    let kept = look(&server, &person, "favourites").is(200).json();
    assert_eq!(
        (&kept["favourites"][0]["key"], &kept["favourites"][0]["page"]["title"]),
        (&json!("notes/shop"), &json!("Shop"))
    );
}

/// Writes the second version of a page.
fn write_again(server: &Server, key: &str, name: &str, value: &Value) {
    let mut change = commit(name, value, "proposed");
    change["expected"][0]["version"] = json!(1);
    server.post(key, "/v1/store/commit", &change).is(200);
}

/// Scenario: one-interface: A yes came in between
#[test]
fn a_page_is_read_and_a_yes_changes_its_mark() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("beta", "people/bo", "approve").1;
    let server = folder.serve();
    let text = "---\nstatus: open\n---\n\n# Shop\n\nSee [[notes/none]]\n";
    server.write(&agent, "notes/shop", &page("Shop", text), "proposed").is(200);
    let first = look(&server, &person, "page?key=notes/shop").is(200);
    let shown = first.json();
    assert_eq!(
        (&shown["key"], &shown["version"], &shown["newest"]),
        (&json!("notes/shop"), &json!(1), &json!(1))
    );
    assert_eq!(shown["text"]["markdown"], text);
    let status = &shown["text"]["properties"]["list"][0];
    assert_eq!((&status["name"], &status["held"]), (&json!("status"), &json!("open")));
    assert_eq!(status["by"]["agent"], "agents/writer");
    assert_eq!(
        (&shown["review"]["standing"], &shown["review"]["kind"]),
        (&json!("waiting"), &json!("document"))
    );
    let known = mark(&first);
    marked(&server, &person, "page?key=notes/shop", Some(&known)).is(304);

    let yes = json!({"act": "approve", "key": "notes/shop", "saw": 1});
    server.post(&person, "/v1/team/review", &yes).is(200);
    let after = marked(&server, &person, "page?key=notes/shop", Some(&known)).is(200).json();
    assert_eq!((&after["version"], &after["review"]["standing"]), (&json!(1), &json!("approved")));
    assert_eq!((&after["text"]["markdown"], &after["text"]["standing"]), (&json!(text), &json!("approved")));

    // Each older version is there, and what changed since.
    write_again(&server, &agent, "notes/shop", &page("Shop", "Milk"));
    let second = look(&server, &person, "page?key=notes/shop&since=1").is(200).json();
    assert_eq!((&second["version"], &second["review"]["since"]), (&json!(2), &json!(1)));
    let old = look(&server, &person, "page?key=notes/shop&version=1").is(200).json();
    assert_eq!(
        (&old["version"], &old["newest"], &old["text"]["markdown"]),
        (&json!(1), &json!(2), &json!(text))
    );
    // What is no text has no text to change.
    server.write(&agent, "notes/count", &json!(7), "proposed").is(200);
    let plain = look(&server, &person, "page?key=notes/count").is(200).json();
    assert_eq!((&plain["text"], &plain["review"]["value"]), (&Value::Null, &json!("7")));

    look(&server, &other, "page?key=notes/shop").refused(404, "unknown_name");
    look(&server, &person, "page?key=notes/shop&version=9").refused(404, "not_found");
    look(&server, &person, "page?key=notes/shop&colour=red").refused(400, "unknown_name");
    look(&server, &person, "page").refused(400, "invalid");
}

#[test]
fn what_waits_and_one_file_are_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.write(&agent, "notes/shop", &page("Shop", "Milk"), "proposed").is(200);
    server.write(&agent, "notes/count", &json!(7), "proposed").is(200);
    let waits = look(&server, &person, "waiting").is(200).json();
    assert_eq!(
        (&waits["artifacts"][0]["key"], &waits["waiting"][0]["key"]),
        (&json!("notes/shop"), &json!("notes/count"))
    );
    assert_eq!(waits["yours"], json!({"asked": [], "asked_total": 0, "waits_for_approval": []}));

    let [one, two] = [b"# One\n".as_slice(), b"# Two\n"].map(|bytes| {
        let sha = crate::running::sha256(bytes);
        server.with(&agent, "PUT", &format!("/v1/files/{sha}"), bytes).is(201);
        json!({"sha256": sha, "size": bytes.len()})
    });
    let files = |file: &Value| json!({"_artifact": {"title": "Kit", "body": {"folder": {"read.md": file}}}});
    server.write(&agent, "kits/one", &files(&one), "proposed").is(200);
    write_again(&server, &agent, "kits/one", &files(&two));
    let file = look(&server, &person, "page/file?key=kits/one&version=2&since=1&path=read.md").is(200).json();
    assert_eq!(
        (&file["show"], &file["change"], &file["size"]),
        (&json!("text"), &json!("changed"), &json!(6))
    );
    look(&server, &person, "page/file?key=kits/one&version=2&path=none.md").refused(404, "not_found");
    look(&server, &person, "page/file?key=kits/one&path=read.md").refused(400, "invalid");
}

/// Moves a page while no server runs. A server lets no move through yet, because the rules look at one address.
pub fn moved(folder: &Folder, from: &str, to: &str, value: &Value, saw: u64) {
    let store = Address::Sqlite(folder.path.join("workspaces/acme/facts.db"));
    let store = AnyStore::open(&store, system_clock().unwrap()).unwrap();
    let [from, to] = [from, to].map(|key| Key::parse(key).unwrap());
    let fact = commit(to.as_str(), value, "proposed")["writes"][0]["fact"].take();
    let fact: Fact = serde_json::from_value(fact).unwrap();
    let write = Write::new(to.clone(), fact).moved_from(from.clone());
    let expected =
        vec![Expected { key: from, version: Some(Version(saw)) }, Expected { key: to, version: None }];
    block_on(store.commit(vec![write], expected, Author::default())).unwrap();
}

/// Scenario: one-interface: Someone uses the older address
/// Scenario: one-interface: The two do not fit
#[test]
fn a_page_is_found_by_its_identity_and_by_an_older_address() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("beta", "people/bo", "approve").1;
    let server = folder.serve();
    server.write(&agent, "notes/shop", &page("Shop", "Milk"), "proposed").is(200);
    write_again(&server, &agent, "notes/shop", &page("Shop", "Bread"));
    server.write(&agent, "notes/tea", &page("Tea", "Green"), "proposed").is(200);
    let before = look(&server, &person, "page?key=notes/shop").is(200).json();
    let id = before["id"].as_str().expect("it has no id").to_owned();
    assert_eq!(before.get("moved_from"), None);
    drop(server);
    moved(&folder, "notes/shop", "sales/shop", &page("Shop", "Bread"), 2);
    let server = folder.serve();

    for what in ["page", "page/versions", "page/made"] {
        let old = look(&server, &person, &format!("{what}?key=notes/shop")).is(200).json();
        assert_eq!(
            (&old["id"], &old["key"], &old["moved_from"]),
            (&json!(id), &json!("sales/shop"), &json!("notes/shop")),
            "{what}"
        );
        for name in [format!("id={id}"), "key=sales/shop".into(), format!("id={id}&key=sales/shop")] {
            let new = look(&server, &person, &format!("{what}?{name}")).is(200).json();
            assert_eq!((&new["id"], &new["key"]), (&json!(id), &json!("sales/shop")), "{what}?{name}");
            assert_eq!(new.get("moved_from"), None, "{what}?{name}");
        }
    }
    // An older version was written somewhere else, and is still a version of the page that stands here.
    let old = look(&server, &person, &format!("page?id={id}&version=1")).is(200).json();
    assert_eq!(
        (&old["key"], &old["text"]["key"], &old["text"]["markdown"]),
        (&json!("sales/shop"), &json!("sales/shop"), &json!("Milk"))
    );
    assert_eq!(look(&server, &person, &format!("page/content?id={id}")).is(200).text(), "Bread");

    // Two names that lead to two pages, and the refusal says where each stands.
    let refused = look(&server, &person, &format!("page?id={id}&key=notes/tea"));
    refused.refused(400, "invalid");
    assert!(
        ["`sales/shop`", "`notes/tea`"].iter().all(|at| refused.text().contains(at)),
        "{}",
        refused.text()
    );
    look(&server, &person, &format!("page?id={id}&key=notes/none")).refused(400, "invalid");
    look(&server, &person, "page?id=shop").refused(400, "invalid");
    look(&server, &person, "page/versions").refused(400, "invalid");
    look(&server, &person, "page?id=F999-AAAAAAAA01").refused(404, "not_found");
    // In another space the identity is worth nothing.
    look(&server, &other, &format!("page?id={id}")).refused(404, "not_found");

    // A change by the older address does not go to the page where it is now.
    let mut change = commit("notes/shop", &page("Shop", "Tea"), "proposed");
    change["expected"][0]["version"] = json!(2);
    let refused = server.post(&agent, "/v1/store/commit", &change);
    refused.refused(409, "moved");
    assert!(refused.text().contains("sales/shop"), "{}", refused.text());
}

/// The same text in three forms is six times as long, so an answer has the one that was asked for.
#[test]
fn a_text_comes_in_the_form_that_was_asked_for() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let text = "Milk and [bread](https://example.com), and tea.\n\n- one\n- two\n\n".repeat(500);
    server.write(&agent, "notes/shop", &page("Shop", &text), "proposed").is(200);
    let read = |form: &str| {
        let answer = look(&server, &agent, &format!("page?key=notes/shop{form}")).is(200);
        let told = answer.json();
        let has = [&told["text"]["markdown"], &told["text"]["doc"], &told["review"]["blocks"]];
        (has.map(|one| !one.is_null()), answer.body.len())
    };
    let (has, size) = read("");
    assert_eq!(has, [true, false, false]);
    assert!(size < text.len() * 2, "{size} bytes for a text of {}", text.len());
    assert_eq!(read("&form=markdown").0, [true, false, false]);
    assert_eq!(read("&form=editor").0, [false, true, false]);
    assert_eq!(read("&form=blocks").0, [false, false, true]);
    look(&server, &agent, "page?key=notes/shop&form=paper").refused(400, "unknown_name");

    // What is no text has one form only, and no question may lose it.
    let table = json!({"_artifact": {"title": "T", "body": {"table": {"columns": ["a"], "rows": [["1"]]}}}});
    server.write(&agent, "notes/table", &table, "proposed").is(200);
    for form in ["", "&form=markdown", "&form=editor"] {
        let told = look(&server, &agent, &format!("page?key=notes/table{form}")).is(200).json();
        assert!(!told["review"]["blocks"].is_null(), "{form}: {told}");
    }
}
