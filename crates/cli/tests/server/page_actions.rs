//! The described way to write a page and to judge it, beside the other ways that lead to the same rules.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::commands::Someone;
use crate::keys::origin;
use crate::people::sign_in;
use crate::reads::{look, moved};

const NOTE: &str = "notes/shop";

struct World {
    folder: Folder,
    server: Server,
    /// Writes, and may not say yes.
    bo: String,
    ana: String,
    reader: String,
    agent: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (bo, ana) = (key("people/bo", "work"), key("people/ana", "approve"));
        let (reader, agent) = (key("people/guest", "read"), key("agents/reader", "work"));
        let server = folder.serve();
        Self { folder, server, bo, ana, reader, agent }
    }

    #[track_caller]
    fn done(&self, key: &str, action: &str, ask: &Value) -> Value {
        act(&self.server, key, action, ask).is(200).json()
    }

    fn page(&self, key: &str) -> Value {
        look(&self.server, &self.ana, &format!("page?key={key}")).is(200).json()
    }

    fn stored(&self, key: &str) -> Value {
        let ask = json!({"keys": [key], "at": "latest"});
        self.server.post(&self.ana, "/v1/store/get", &ask).is(200).json()["records"][0].clone()
    }

    fn text(&self, key: &str) -> String {
        self.page(key)["text"]["markdown"].as_str().unwrap().to_owned()
    }

    /// As the app of today sends it.
    fn browser(&self, key: &str, path: &str, ask: &Value) -> Answer {
        let cookie = sign_in(&self.server, key);
        let origin = origin(&self.server.address);
        let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
        self.server.ask("POST", path, &headers, ask.to_string().as_bytes())
    }
}

fn paragraph(words: &str) -> Value {
    json!({"type": "paragraph", "content": [{"type": "text", "text": words}]})
}

/// Scenario: one-interface: Four ways, one result
#[test]
fn a_page_is_saved_in_four_ways_with_one_result() {
    let all = World::new();
    let names = ["teas/app", "teas/line", "teas/tool", "teas/plain"];
    for name in names {
        all.done(&all.ana, "page.save", &json!({"key": name, "title": "Tea", "text": "Mild\n"}));
    }
    let [app, line, tool, plain] = names;
    let left = json!([{"was": 0, "node": paragraph("Strong")}]);
    all.browser(&all.bo, "/api/page/save", &json!({"key": app, "saw": 1, "left": left})).is(200);
    let someone = Someone::logged_in(&all.server, &all.bo);
    someone.write("tea.md", "Strong\n");
    someone.json(&["artifact", "put", line, "tea.md", "--saw", "1", "--title", "Tea"]);
    let document = json!({"key": tool, "saw": 1, "title": "Tea", "markdown": "Strong\n"});
    // The tool to hand in belongs to a task.
    let task = json!({"name": "tea", "title": "Tea", "goal": "Say how strong it is"});
    all.done(&all.ana, "task.assign", &json!({"tasks": [task]}));
    let held = all.server.tool(&all.bo, "claim", &json!({})).unwrap()["held"].clone();
    let push = json!({"held": held, "note": "x", "done": true, "documents": [document]});
    all.server.tool(&all.bo, "push", &push).unwrap();
    all.done(&all.bo, "page.save", &json!({"key": plain, "saw": 1, "text": "Strong\n"}));

    let stands = |key: &str| {
        let record = all.stored(key);
        let one = |name: &str| record["fact"][name].clone();
        (record["version"].clone(), one("value"), one("kind"), one("status"), record["by"]["person"].clone())
    };
    for name in names {
        assert_eq!(stands(name), stands(plain), "{name}");
    }
    assert_eq!(stands(plain).0, 2);

    // And whoever may only read hears the same no.
    let ask = json!({"key": plain, "saw": 2, "text": "Mine"});
    act(&all.server, &all.reader, "page.save", &ask).refused(403, "forbidden");
    all.browser(&all.reader, "/api/page/save", &json!({"key": plain, "saw": 2, "left": left}))
        .refused(403, "forbidden");
    let guest = Someone::logged_in(&all.server, &all.reader);
    guest.write("tea.md", "Mine\n");
    let put = ["artifact", "put", plain, "tea.md", "--saw", "2", "--title", "Tea"];
    assert_eq!(guest.refused_in(&guest.work, &put)["code"], "forbidden");
    // Over MCP they are not even offered the tool.
    let refused = all.server.tool(&all.reader, "push", &json!({"held": held, "note": "x"})).unwrap_err();
    assert!(refused["error"]["message"].as_str().unwrap().contains("no tool `push`"), "{refused}");

    // What nobody may write as a page gets the same word in each way.
    let ours = "sys/tasks/tea";
    act(&all.server, &all.bo, "page.save", &json!({"key": ours, "text": "Mine"})).refused(400, "invalid");
    all.browser(&all.bo, "/api/page/save", &json!({"key": ours, "left": left})).refused(400, "invalid");
    let put = ["artifact", "put", ours, "tea.md", "--title", "Tea"];
    assert_eq!(someone.refused_in(&someone.work, &put)["code"], "invalid");
    all.done(&all.ana, "task.assign", &json!({"tasks": [{"name": "more", "title": "More", "goal": "x"}]}));
    let held = all.server.tool(&all.bo, "claim", &json!({})).unwrap()["held"].clone();
    let document = json!({"key": ours, "title": "Tea", "markdown": "Mine"});
    let push = json!({"held": held, "note": "x", "documents": [document]});
    assert_eq!(all.server.tool(&all.bo, "push", &push).unwrap_err()["code"], "invalid");
    assert_eq!(stands(plain).0, 2);
}

#[test]
fn a_page_is_saved_as_text_as_parts_and_as_edits() {
    let all = World::new();
    let made = all.done(&all.bo, "page.save", &json!({"key": NOTE, "title": "Shop", "text": "One\n\nTwo\n"}));
    assert_eq!((&made["key"], &made["version"], &made["written"]), (&json!(NOTE), &json!(1), &json!(true)));
    assert!(made["id"].is_string(), "{made}");
    let id = &made["id"];

    let edits = json!([{"old": "One", "new": "1"}]);
    let saved = all.done(&all.bo, "page.save", &json!({"id": id, "saw": 1, "edits": edits}));
    assert_eq!((&saved["version"], &saved["joined"]), (&json!(2), &json!(false)));
    // Someone else had the older version open. Another part of it is joined.
    let parts = json!([{"same": 0}, {"was": 1, "node": paragraph("2")}]);
    let saved = all.done(&all.ana, "page.save", &json!({"id": id, "saw": 1, "parts": parts}));
    assert_eq!((&saved["version"], &saved["joined"]), (&json!(3), &json!(true)));
    assert_eq!(all.text(NOTE), "1\n\n2\n");
    let saved = all.done(&all.bo, "page.save", &json!({"id": id, "saw": 3, "text": "1\n\n2\n"}));
    assert_eq!((&saved["version"], &saved["written"]), (&json!(3), &json!(false)));

    // The same part: nothing is written, and both are shown.
    let refused =
        act(&all.server, &all.bo, "page.save", &json!({"id": id, "saw": 1, "text": "Uno\n\nTwo\n"}));
    refused.refused(409, "both");
    let both = refused.json();
    assert_eq!((&both["newest"], both["clashes"].as_array().unwrap().len()), (&json!(3), 1));

    let no = |ask: &Value, status, code: &str| {
        act(&all.server, &all.bo, "page.save", ask).refused(status, code);
    };
    no(&json!({"key": NOTE, "text": "New"}), 409, "exists");
    no(&json!({"key": NOTE, "saw": 1, "edits": edits}), 409, "conflict");
    no(&json!({"key": "notes/none", "saw": 1, "text": "x"}), 404, "unknown_name");
    no(&json!({"key": "notes/new", "edits": edits}), 400, "invalid");
    no(&json!({"key": NOTE, "saw": 3}), 400, "invalid");
    no(&json!({"key": NOTE, "saw": 3, "text": "x", "parts": []}), 400, "invalid");
    no(&json!({"key": NOTE, "saw": 3, "title": "x", "edits": edits}), 400, "invalid");
    no(&json!({"key": "sys/drafts/may/1", "text": "x"}), 400, "invalid");
    assert_eq!(all.stored(NOTE)["version"], 3);
}

/// Scenario: one-interface: Someone uses the older address
/// Scenario: one-interface: The two do not fit
#[test]
fn a_change_by_an_older_address_is_refused_and_by_the_id_it_is_done() {
    let mut all = World::new();
    let id =
        all.done(&all.bo, "page.save", &json!({"key": NOTE, "title": "Shop", "text": "One"}))["id"].clone();
    all.done(&all.bo, "page.save", &json!({"key": "notes/tea", "text": "Tea"}));
    let page = json!({"_artifact": {"title": "Shop", "body": {"markdown": "One"}}});
    all.server.stop();
    assert_eq!(all.server.ended(), Some(0));
    moved(&all.folder, NOTE, "sales/shop", &page, 1);
    all.server = all.folder.serve();
    let now = all.page("sales/shop");
    let (saw, shown) = (&now["version"], &now["review"]["shown"]);
    assert_eq!(now["id"], id);

    let older = json!({"key": NOTE, "version": saw});
    for (action, ask) in [
        ("page.save", json!({"key": NOTE, "saw": saw, "text": "Two"})),
        ("page.save", json!({"key": NOTE, "text": "Two"})),
        ("page.decide", json!({"key": NOTE, "saw": saw, "act": "approve", "shown": shown})),
        ("page.comment", json!({"key": NOTE, "saw": saw, "text": "Why?"})),
        ("page.still_right", json!({"key": NOTE, "saw": saw, "moved": []})),
        ("page.trash", json!({"key": NOTE, "saw": saw})),
        ("page.restore", json!({"key": NOTE, "saw": saw})),
        ("question.ask", json!({"page": older, "for": "agents/reader", "question": "Why?"})),
    ] {
        let refused = act(&all.server, &all.ana, action, &ask);
        refused.refused(409, "moved");
        let said = refused.json();
        assert_eq!((&said["id"], &said["key"]), (&id, &json!("sales/shop")), "{action}: {said}");
    }
    let both = json!({"id": id, "key": "notes/tea", "saw": saw, "text": "Two"});
    let refused = act(&all.server, &all.ana, "page.save", &both);
    refused.refused(400, "invalid");
    assert!(
        refused.text().contains("sales/shop") && refused.text().contains("notes/tea"),
        "{}",
        refused.text()
    );
    assert_eq!(all.stored("sales/shop")["version"], *saw);

    let saved = all.done(&all.ana, "page.save", &json!({"id": id, "saw": saw, "text": "Two"}));
    assert_eq!((&saved["key"], &saved["id"]), (&json!("sales/shop"), &id));
    assert_eq!(all.text("sales/shop"), "Two");
}

/// Scenario: one-interface: Four ways, one result
#[test]
fn a_page_is_approved_refused_and_spoken_about() {
    let all = World::new();
    all.done(&all.bo, "page.save", &json!({"key": NOTE, "title": "Shop", "text": "Milk"}));
    let page = all.page(NOTE);
    let (saw, shown) = (&page["version"], &page["review"]["shown"]);
    // Whoever writes may speak, and not decide.
    let said = all.done(
        &all.bo,
        "page.comment",
        &json!({"key": NOTE, "saw": saw, "text": "Which milk?", "shown": shown}),
    );
    assert_eq!((&said["key"], &said["version"], &said["id"]), (&json!(NOTE), saw, &page["id"]));
    let comment = said["comment"].as_str().unwrap().to_owned();
    assert_eq!(all.stored(&comment)["fact"]["text"], "Which milk?");
    let yes = json!({"key": NOTE, "saw": saw, "act": "approve", "shown": shown});
    act(&all.server, &all.bo, "page.decide", &yes).refused(403, "forbidden");
    act(&all.server, &all.bo, "page.settle", &json!({"comment": comment})).refused(403, "forbidden");
    all.done(&all.ana, "page.settle", &json!({"comment": comment}));
    assert_eq!(all.stored(&comment)["fact"]["status"], "superseded");

    // A yes to something else than what was on the screen is none, in the app of today and here.
    let wrong = json!({"key": NOTE, "saw": saw, "act": "approve", "shown": "x"});
    act(&all.server, &all.ana, "page.decide", &wrong).refused(409, "conflict");
    let no = json!({"key": NOTE, "saw": saw, "act": "refuse", "shown": shown});
    act(&all.server, &all.ana, "page.decide", &no).refused(400, "invalid");
    act(
        &all.server,
        &all.ana,
        "page.decide",
        &json!({"key": NOTE, "saw": saw, "act": "comment", "text": "x"}),
    )
    .refused(400, "unknown_name");
    let done = all.done(&all.ana, "page.decide", &yes);
    assert_eq!((&done["key"], &done["version"]), (&json!(NOTE), saw));
    let decision = done["decision"]["key"].as_str().unwrap().to_owned();
    // It is decided like that already, so nothing is written.
    let again = all.done(&all.ana, "page.decide", &yes);
    assert_eq!((&again["decision"], &again["commit"]), (&Value::Null, &done["commit"]));

    // The app of today and the older way of a program, each about a page of its own.
    for (name, way) in [("notes/a", "app"), ("notes/b", "team")] {
        all.done(&all.bo, "page.save", &json!({"key": name, "title": "Shop", "text": "Milk"}));
        let shown = &all.page(name)["review"]["shown"];
        if way == "app" {
            let ask = json!({"act": "approve", "key": name, "version": 1, "shown": shown});
            all.browser(&all.ana, "/api/decide", &ask).is(200);
        } else {
            all.server
                .post(&all.ana, "/v1/team/review", &json!({"act": "approve", "key": name, "saw": 1}))
                .is(200);
        }
        let one = |key: &str| {
            let fact = all.stored(key)["fact"].clone();
            (fact["value"].clone(), fact["status"].clone(), fact["text"].clone())
        };
        assert_eq!(one(&format!("sys/reviews/{name}/decision")), one(&decision), "{way}");
    }

    // While the page is read, someone writes: the yes is about the older version.
    all.done(&all.bo, "page.save", &json!({"key": NOTE, "saw": 1, "text": "Tea"}));
    act(
        &all.server,
        &all.ana,
        "page.decide",
        &json!({"key": NOTE, "saw": 1, "act": "refuse", "text": "No", "shown": shown}),
    )
    .refused(409, "conflict");
}

#[test]
fn a_draft_is_put_in_its_place() {
    let all = World::new();
    let task = json!({"name": "write", "title": "Write", "goal": "Say it", "for": "agents/reader", "needs_yes": true});
    all.done(&all.ana, "task.assign", &json!({"tasks": [task]}));
    let held = all.done(&all.agent, "task.claim", &json!({}))["held"].clone();
    let artifact = json!({"_artifact": {"title": "May", "body": {"markdown": "Good"}}});
    let push = json!({"held": held, "done": true, "note": "x", "artifacts": [{"key": "reports/may", "artifact": artifact}]});
    let draft = all.done(&all.agent, "task.hand_in", &push)["written"][0].clone();
    let page =
        look(&all.server, &all.ana, &format!("page?key={}", draft["key"].as_str().unwrap())).is(200).json();
    let shown = &page["review"]["shown"];
    let yes =
        json!({"key": draft["key"], "saw": 1, "act": "approve", "shown": shown, "place": "reports/may-2"});
    let done = all.done(&all.ana, "page.decide", &yes);
    let stands = &done["stands"];
    assert_eq!((&stands["key"], &stands["version"]), (&json!("reports/may-2"), &json!(1)));
    assert_eq!(stands["id"], all.page("reports/may-2")["id"]);
    assert_eq!(all.text("reports/may-2"), "Good");
    // A place is only for a yes to a draft.
    let wrong = json!({"key": "reports/may-2", "saw": 1, "act": "approve", "place": "reports/x"});
    act(&all.server, &all.ana, "page.decide", &wrong).refused(400, "invalid");
}

#[test]
fn a_page_is_still_right_and_goes_to_the_trash_and_back() {
    let all = World::new();
    all.server.write(&all.bo, "prices/milk", &json!(1.2), "proposed").is(200);
    let page = json!({"_artifact": {"title": "Shop", "body": {"markdown": "Milk is there"}}});
    let fact = json!({"value": page, "kind": "asserted", "status": "proposed", "rests_on": [{"key": "prices/milk", "version": 1}]});
    let write =
        json!({"writes": [{"key": NOTE, "fact": fact}], "expected": [{"key": NOTE, "version": null}]});
    all.server.post(&all.bo, "/v1/store/commit", &write).is(200);
    let right = json!({"key": NOTE, "saw": 1, "moved": []});
    act(&all.server, &all.ana, "page.still_right", &right).refused(400, "not_approved");
    all.done(&all.ana, "page.decide", &json!({"key": NOTE, "saw": 1, "act": "approve"}));
    let change = json!({"writes": [{"key": "prices/milk", "fact": {"value": 1.5, "kind": "asserted", "status": "proposed", "rests_on": []}}], "expected": [{"key": "prices/milk", "version": 1}]});
    all.server.post(&all.bo, "/v1/store/commit", &change).is(200);
    act(&all.server, &all.ana, "page.still_right", &right).refused(409, "conflict");
    let right = json!({"key": NOTE, "saw": 1, "moved": [{"key": "prices/milk", "version": 2}]});
    act(&all.server, &all.bo, "page.still_right", &right).refused(403, "forbidden");
    let done = all.done(&all.ana, "page.still_right", &right);
    assert_eq!((&done["key"], &done["version"]), (&json!(NOTE), &json!(2)));

    act(&all.server, &all.bo, "page.trash", &json!({"key": NOTE, "saw": 1})).refused(409, "conflict");
    // It has a yes, so only who may approve throws it away at once.
    let thrown = all.done(&all.ana, "page.trash", &json!({"id": done["id"], "saw": 2}));
    assert_eq!((&thrown["key"], &thrown["version"]), (&json!(NOTE), &json!(3)));
    act(&all.server, &all.bo, "page.trash", &json!({"key": NOTE, "saw": 3})).refused(400, "invalid");
    act(&all.server, &all.bo, "page.save", &json!({"key": NOTE, "saw": 3, "text": "x"}))
        .refused(409, "trashed");
    let back = all.done(&all.bo, "page.restore", &json!({"key": NOTE, "saw": 3}));
    assert_eq!((&back["version"], all.text(NOTE)), (&json!(4), "Milk is there".into()));
}

#[test]
fn a_question_is_asked_answered_kept_and_closed() {
    let all = World::new();
    all.done(&all.bo, "page.save", &json!({"key": NOTE, "title": "Shop", "text": "Sales fell."}));
    let ask = json!({"page": {"key": NOTE, "version": 1}, "for": "agents/reader", "question": "Why?"});
    let answered = || {
        let question = all.done(&all.bo, "question.ask", &ask)["question"].clone();
        let held = all.done(&all.agent, "task.claim", &json!({"task": question}))["held"].clone();
        let line =
            all.done(&all.agent, "question.reply", &json!({"held": held, "text": "The shop was closed."}));
        assert_eq!((&line["key"], &line["state"]), (&question, &json!("done")));
        (question, line["version"].clone())
    };
    act(&all.server, &all.agent, "question.ask", &ask).refused(400, "invalid");
    let (question, saw) = answered();
    let kept = all.done(&all.bo, "question.keep", &json!({"question": question, "saw": saw, "page": 1}));
    assert_eq!((&kept["key"], &kept["version"]), (&json!(NOTE), &json!(2)));
    assert!(kept["id"].is_string(), "{kept}");
    assert_eq!(all.text(NOTE), "Sales fell.\n\nThe shop was closed.\n");
    act(&all.server, &all.bo, "question.keep", &json!({"question": question, "saw": saw, "page": 1}))
        .refused(409, "conflict");
    let whole = json!({"question": question, "saw": saw, "page": 2, "text": "Closed, so sales fell."});
    assert_eq!(all.done(&all.bo, "question.keep", &whole)["version"], 3);
    assert_eq!(all.text(NOTE), "Closed, so sales fell.");

    let work = json!({"question": question, "saw": saw, "title": "Open again", "goal": "Open the shop"});
    assert_eq!(all.done(&all.bo, "question.make_work", &work)["title"], "Open again");
    let close = json!({"question": question, "saw": saw});
    all.done(&all.bo, "question.close", &close);
    act(&all.server, &all.bo, "question.close", &close).refused(409, "conflict");
    act(&all.server, &all.bo, "question.keep", &json!({"question": NOTE, "saw": 1, "page": 1}))
        .refused(400, "invalid");
}

/// What someone has seen can be told by what the page is, too.
#[test]
fn a_page_is_seen_by_its_id() {
    let all = World::new();
    let id = all.done(&all.bo, "page.save", &json!({"key": NOTE, "text": "One"}))["id"].clone();
    all.done(&all.bo, "page.save", &json!({"key": "notes/tea", "text": "Tea"}));
    let day = || look(&all.server, &all.reader, "today").is(200).json();
    let before = day();
    assert_eq!(before["news"]["total"], 2);
    all.done(&all.reader, "page.seen", &json!({"upto": before["upto"], "id": id}));
    assert_eq!(day()["news"]["total"], 1);
    let refused = json!({"upto": before["upto"], "id": "F999-AAAAAAAA01"});
    act(&all.server, &all.reader, "page.seen", &refused).refused(404, "not_found");
    assert_eq!(day()["news"]["total"], 1);
}

/// A browser has a cookie. A screen that forgets what it showed must not take a yes for something else.
#[test]
fn a_browser_says_what_was_on_the_screen() {
    let all = World::new();
    all.done(&all.bo, "page.save", &json!({"key": NOTE, "title": "Shop", "text": "Milk"}));
    let page = all.page(NOTE);
    for act in ["approve", "refuse"] {
        let ask = json!({"key": NOTE, "saw": 1, "act": act, "text": "Because"});
        let refused = all.browser(&all.ana, "/v1/do/page.decide", &ask);
        refused.refused(400, "invalid");
        assert!(refused.text().contains("`shown`"), "{}", refused.text());
    }
    assert_eq!(all.stored(NOTE)["fact"]["status"], "proposed");
    assert!(all.stored(&format!("sys/reviews/{NOTE}/decision")).is_null());
    let yes = json!({"key": NOTE, "saw": 1, "act": "approve", "shown": page["review"]["shown"]});
    let done = all.browser(&all.ana, "/v1/do/page.decide", &yes).is(200).json();
    assert!(done["decision"].is_object() && done.get("problem").is_none(), "{done}");
}

/// The marks of new values are kept beside the keys. If they cannot be taken away, the yes still stands.
#[test]
fn a_yes_that_counts_is_told_also_if_its_marks_stay() {
    let mut all = World::new();
    let front = |stock: u8| format!("---\nstock: {stock}\n---\n\nMilk\n");
    for name in ["teas/a", "teas/b"] {
        all.done(&all.bo, "page.save", &json!({"key": name, "text": front(1)}));
    }
    all.server.stop();
    assert_eq!(all.server.ended(), Some(0));
    let keys = rusqlite::Connection::open(all.folder.path.join("keys.db")).unwrap();
    let full = "CREATE TRIGGER full BEFORE INSERT ON seen BEGIN SELECT RAISE(ABORT, 'full'); END";
    keys.execute_batch(full).unwrap();
    drop(keys);
    all.server = all.folder.serve();

    let yes = |key: &str, shown: &Value| json!({"key": key, "saw": 1, "act": "approve", "shown": shown});
    let shown = all.page("teas/a")["review"]["shown"].clone();
    let done = all.done(&all.ana, "page.decide", &yes("teas/a", &shown));
    assert!(done["decision"].is_object(), "{done}");
    assert!(done["problem"].as_str().unwrap().contains("counts"), "{done}");
    // It is decided already, and the marks are still there.
    let again = all.done(&all.ana, "page.decide", &yes("teas/a", &shown));
    assert!(again.get("decision").is_none() && again["problem"].is_string(), "{again}");
    let right = json!({"key": "teas/a", "saw": 1, "moved": []});
    let right = all.done(&all.ana, "page.still_right", &right);
    assert_eq!((&right["key"], &right["version"]), (&json!("teas/a"), &json!(1)));
    assert!(right["problem"].as_str().unwrap().contains("counts"), "{right}");

    // The app of today says yes too.
    let shown = all.page("teas/b")["review"]["shown"].clone();
    let ask = json!({"act": "approve", "key": "teas/b", "version": 1, "shown": shown});
    all.browser(&all.ana, "/api/decide", &ask).is(200);
    all.browser(&all.ana, "/api/page/still", &json!({"key": "teas/b", "saw": 1, "moved": []})).is(200);
}
