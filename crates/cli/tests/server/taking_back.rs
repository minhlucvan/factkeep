//! What a person sees before a yes, and the way back from it, over HTTP and on the command line.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::person;
use crate::reads::look;

const PAGE: &str = "shop/launch";

struct Shop {
    server: Server,
    ana: String,
    others: Vec<(String, u16, &'static str)>,
    _folder: Folder,
}

/// An approved page that an agent changed.
fn shop() -> Shop {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let ana = key("acme", "people/ana", "approve");
    let stock = key("acme", "agents/stock", "work");
    let others = vec![
        (key("beta", "people/bo", "manage"), 404, "not_found"),
        (key("acme", "people/guest", "read"), 403, "forbidden"),
        (key("acme", "people/tom", "work"), 403, "forbidden"),
        (stock.clone(), 403, "forbidden"),
    ];
    let server = folder.serve();
    let page = |text: &str| json!({"_artifact": {"title": "The launch", "body": {"markdown": text}}});
    server.write(&ana, PAGE, &page("We have 42 shops."), "proposed").is(200);
    act(&server, &ana, "page.decide", &json!({"key": PAGE, "saw": 1, "act": "approve"})).is(200);
    let save = json!({"key": PAGE, "saw": 1, "text": "We have 40 shops."});
    act(&server, &stock, "page.save", &save).is(200);
    Shop { server, ana, others, _folder: folder }
}

impl Shop {
    fn waits(&self) -> Value {
        look(&self.server, &self.ana, "today").is(200).json()["yes"]["total"].clone()
    }
}

/// Scenario: decide-today: A changed page waits
/// Scenario: decide-today: A yes is taken back
#[test]
fn a_yes_and_its_way_back() {
    let shop = shop();
    assert_eq!(shop.waits(), json!(1));
    let one = look(&shop.server, &shop.ana, "today/one?key=shop%2Flaunch").is(200).json();
    let text = one["changes"].to_string();
    assert!(text.contains("42 shops") && text.contains("40 shops"), "{one}");

    // A yes that names what was shown counts, and one that names something else does not.
    let other = json!({"key": PAGE, "saw": 2, "act": "approve", "shown": "0".repeat(64)});
    assert_ne!(act(&shop.server, &shop.ana, "page.decide", &other).status, 200);
    let yes = json!({"key": PAGE, "saw": 2, "act": "approve", "shown": one["shown"]});
    let decided = act(&shop.server, &shop.ana, "page.decide", &yes).is(200).json();
    assert_eq!(shop.waits(), json!(0));
    look(&shop.server, &shop.ana, "today/one?key=shop%2Flaunch").refused(400, "invalid");
    let back = json!({"key": PAGE, "decision": decided["decision"]["version"]});
    act(&shop.server, &shop.ana, "page.take_back", &back).is(200);
    assert_eq!(shop.waits(), json!(1));
    act(&shop.server, &shop.ana, "page.take_back", &back).refused(400, "invalid");
}

#[test]
fn who_may_not_take_it_back() {
    let shop = shop();
    let back = json!({"key": PAGE, "decision": 1});
    for (key, status, code) in &shop.others {
        let named = if *status == 404 { "unknown_name" } else { code };
        act(&shop.server, key, "page.take_back", &back).refused(*status, named);
        look(&shop.server, key, "today/one?key=shop%2Flaunch").refused(*status, code);
    }
    assert_eq!(shop.waits(), json!(1), "nothing was written");
}

#[test]
fn a_yes_is_taken_back_from_the_command_line() {
    let shop = shop();
    let ana = person(&shop.server, &shop.ana);
    ana.json(&["approve", PAGE, "--saw", "2"]);
    assert_eq!(shop.waits(), json!(0));
    ana.json(&["take-back", PAGE, "--decision", "2"]);
    assert_eq!(shop.waits(), json!(1));
}

/// Scenario: decide-today: Something is put aside
/// Scenario: decide-today: It comes back
#[test]
fn something_is_put_aside_and_comes_back() {
    let shop = shop();
    let later = |key: &str, ask: &Value| act(&shop.server, key, "today.later", ask);
    let ask = json!({"key": PAGE, "version": 2, "until": "2999-01-04"});
    let was = later(&shop.ana, &ask).is(200).json();
    let today = look(&shop.server, &shop.ana, "today").is(200).json();
    assert_eq!((&today["yes"]["total"], &today["aside_total"]), (&json!(0), &json!(1)));
    assert_eq!(
        (&today["aside"][0]["key"], &today["aside"][0]["until"]),
        (&json!(PAGE), &json!("2999-01-04"))
    );
    later(&shop.ana, &was["undo"]).is(200);
    assert_eq!(shop.waits(), json!(1));
    // The list is there without anything in it, so that a program knows that this server can do it. The clock is kept.
    let today = look(&shop.server, &shop.ana, "today").is(200).json();
    assert_eq!((&today["aside"], &today["aside_total"]), (&json!([]), &json!(0)));
    let far = json!({"key": PAGE, "version": 2, "until": "2999-01-04", "offset": 420});
    later(&shop.ana, &far).is(200);
    let again = json!({"key": PAGE, "version": 2, "until": "2999-01-09"});
    let undo = later(&shop.ana, &again).is(200).json()["undo"].clone();
    assert_eq!(undo, far);
    later(&shop.ana, &json!({"key": PAGE, "version": 2})).is(200);
    later(&shop.ana, &json!({"key": PAGE, "version": 1, "until": "2999-01-04"})).refused(400, "invalid");
    for (key, ..) in &shop.others {
        assert_ne!(later(key, &ask).status, 200);
    }
    assert_eq!(shop.waits(), json!(1), "nobody hides it from someone else");
}

/// Scenario: decide-today: A task for today
#[test]
fn a_task_is_taken_for_a_day() {
    let shop = shop();
    let ana =
        json!({"tasks": [{"name": "call", "title": "Call the shop", "goal": "Ask", "for": "people/ana"}]});
    let made = act(&shop.server, &shop.ana, "task.assign", &ana).is(200).json();
    let task = made["tasks"][0].clone();
    let take = |key: &str, ask: &Value| act(&shop.server, key, "today.take", ask);
    let ask = json!({"task": task, "day": "2999-01-04"});
    let was = take(&shop.ana, &ask).is(200).json();
    let days = || look(&shop.server, &shop.ana, "my-tasks").is(200).json()["days"].clone();
    assert_eq!(days(), json!([ask]));
    for (key, ..) in &shop.others {
        assert_ne!(take(key, &ask).status, 200, "it is no task of theirs");
        let theirs = look(&shop.server, key, "my-tasks");
        assert!(theirs.status != 200 || theirs.json()["days"] == json!([]));
    }
    take(&shop.ana, &json!({"task": "sys/tasks/none", "day": "2999-01-04"})).refused(404, "not_found");
    take(&shop.ana, &was["undo"]).is(200);
    assert_eq!(days(), json!([]));
}

/// Scenario: decide-today: Small changes come together
#[test]
fn what_is_alike_is_only_for_one_who_decides() {
    let shop = shop();
    let alike = |key: &str| look(&shop.server, key, "today/alike");
    assert_eq!(alike(&shop.ana).is(200).json(), json!({"groups": []}), "one change alone is no group");
    let stock = &shop.others[3].0;
    assert_ne!(alike(stock).status, 200);
    assert_ne!(look(&shop.server, "no-key", "today/alike").status, 200);
}

/// Scenario: decide-today: The day before
#[test]
fn a_day_that_is_over() {
    let shop = shop();
    let past = |key: &str, day: &str| look(&shop.server, key, &format!("today/past?day={day}"));
    let empty = past(&shop.ana, "2020-01-01").is(200).json();
    assert_eq!((&empty["decided_total"], &empty["without"]), (&json!(0), &json!([])));
    past(&shop.ana, "2999-01-01").refused(400, "invalid");
    let stock = &shop.others[3].0;
    past(stock, "2020-01-01").refused(400, "invalid");
    past(&shop.ana, "2020-01-01&offset=420").is(200);
    past(&shop.ana, "2020-01-01&offset=-300").is(200);
    past(&shop.ana, "2020-01-01&offset=900").refused(400, "invalid");
}

/// Scenario: decide-today: A no to a change outside a task
#[test]
fn the_agent_hears_of_a_no_and_nobody_else_does() {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let ana = key("acme", "people/ana", "approve");
    let writer = key("acme", "agents/writer", "work");
    let others = [
        key("acme", "agents/reader", "work"),
        key("acme", "people/bo", "read"),
        key("beta", "agents/writer", "work"),
    ];
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "The launch", "body": {"markdown": "In July\n"}}});
    server.write(&writer, "shop/launch", &page, "proposed").is(200);
    let inbox = |key: &str| server.with(key, "GET", "/v1/inbox", b"").is(200).json();
    assert!(inbox(&writer).get("refused").is_none(), "nothing is told as long as there is nothing");
    let no = json!({"key": "shop/launch", "saw": 1, "act": "refuse", "text": "June is missing"});
    server.post(&ana, "/v1/do/page.decide", &no).is(200);

    let told = inbox(&writer);
    let one = &told["refused"][0];
    assert_eq!(
        (&one["key"], &one["version"], &one["title"], &one["by"], &one["words"]),
        (
            &json!("shop/launch"),
            &json!(1),
            &json!("The launch"),
            &json!("people/ana"),
            &json!("June is missing")
        )
    );
    assert_eq!((&told["refused_total"], &told["ready"]), (&json!(1), &json!([])), "it is no task");
    let shown = server.tool(&writer, "inbox", &json!({})).unwrap();
    assert_eq!(shown["refused"][0]["words"], "June is missing", "{shown}");
    assert!(shown["refused_note"].as_str().unwrap().contains("A person said no"), "{shown}");
    for other in &others {
        assert!(inbox(other).get("refused").is_none());
    }
}

/// Scenario: decide-today: Today names a property as its page does
#[test]
fn what_changed_has_the_names_of_the_page() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let stock = folder.key("acme", "agents/stock", "work").1;
    let server = folder.serve();
    let has = json!({"format": 2, "properties": [
        {"id": "s", "name": "Grams left", "field": "stock", "type": "number", "unit": "g"},
    ]});
    let views = json!({"_artifact": {"title": "Views", "body": {"json": has}}});
    server.write(&ana, "varieties/collection.views", &views, "proposed").is(200);
    let page = "varieties/red-kuri";
    let text = json!({"_artifact": {"title": "Red Kuri", "body": {"markdown": "---\nstock: 310\nplace: shed\n---\n\nSow it.\n"}}});
    server.write(&ana, page, &text, "proposed").is(200);
    act(&server, &ana, "page.decide", &json!({"key": page, "saw": 1, "act": "approve"})).is(200);
    for (name, was, now) in [("stock", "310", "140"), ("place", "shed", "cold room")] {
        let set = json!({"key": page, "name": name, "was": was, "now": now});
        act(&server, &stock, "page.set", &set).is(200);
    }

    let one = look(&server, &ana, "today/one?key=varieties%2Fred-kuri").is(200).json();
    let named = json!([
        {"property": "stock", "called": "Grams left", "type": "number", "unit": "g", "before": "310", "after": "140"},
        // Nobody described this one, so it has the word of the page.
        {"property": "place", "called": "place", "before": "shed", "after": "cold room"},
    ]);
    assert_eq!(one["changes"], named, "{one}");

    let journal = look(&server, &ana, "journal").is(200).json().to_string();
    let value =
        r#"{"called":"Grams left","name":"stock","now":"140","type":"number","unit":"g","was":"310"}"#;
    assert!(journal.contains(value), "{journal}");
}
