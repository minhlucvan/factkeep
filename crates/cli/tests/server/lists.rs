//! What a list says of itself, and that nothing is lost if something changes while someone reads it part by part.

use factkeep_app::{Address, AnyStore, system_clock};
use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server, commit};
use crate::reads::{look, page};

/// Reads a list to its end and does something else before each further part. Gives each entry, and the last part.
fn to_the_end(
    server: &Server,
    key: &str,
    what: &str,
    name: impl Fn(&Value) -> Vec<String>,
    mut between: impl FnMut(usize),
) -> (Vec<String>, Value) {
    let mut found = Vec::new();
    let mut part = look(server, key, what).is(200).json();
    for count in 0.. {
        assert!(count < 100, "{what} has no end");
        found.extend(name(&part));
        let Some(next) = part["next"].as_str() else { break };
        assert_eq!(part["complete"], false, "{what}");
        between(count);
        let before = part["upto"].as_u64().unwrap();
        let sign = if what.contains('?') { '&' } else { '?' };
        part = look(server, key, &format!("{what}{sign}cursor={next}")).is(200).json();
        assert!(part["upto"].as_u64().unwrap() > before, "{what} does not say that it is of a later moment");
    }
    (found, part)
}

/// The words in this field of each entry.
fn each(list: &'static str, field: &'static str) -> impl Fn(&Value) -> Vec<String> {
    move |part| {
        let entries = part[list].as_array().unwrap_or_else(|| panic!("no {list} in {part}"));
        entries.iter().map(|one| one[field].as_str().unwrap().to_owned()).collect()
    }
}

fn once(mut found: Vec<String>, what: &str) -> Vec<String> {
    let all = found.len();
    found.sort();
    found.dedup();
    assert_eq!(found.len(), all, "{what} gave something twice");
    found
}

fn text(rank: usize) -> Value {
    page(&format!("Tea {rank:02}"), &format!("---\nrank: {rank}\nstate: open\n---\n\nTea and milk\n"))
}

fn trash(server: &Server, key: &str, name: &str, saw: u64) {
    let mut change = commit(
        name,
        &json!({"_artifact": {"title": name, "body": {"markdown": "x"}, "trashed": true}}),
        "proposed",
    );
    if saw > 0 {
        change["expected"][0]["version"] = json!(saw);
    }
    server.post(key, "/v1/store/commit", &change).is(200);
}

/// A space with nine pages, `teas/1` to `teas/9`.
fn nine() -> (Folder, String, String) {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    for rank in 1..10 {
        server.write(&agent, &format!("teas/{rank}"), &text(rank), "proposed").is(200);
    }
    drop(server);
    (folder, agent, person)
}

/// Writes before what was read, takes the last entry away, takes one away that comes later, and writes at the end.
fn disturb(server: &Server, key: &str, count: usize, last: &str) {
    match count {
        0 => _ = server.write(key, "teas/0", &text(0), "proposed").is(200),
        1 => trash(server, key, last, 1),
        2 => _ = server.write(key, "teas/a", &text(99), "proposed").is(200),
        _ => _ = server.write(key, &format!("notes/{count}"), &json!(count), "proposed").is(200),
    }
}

/// Scenario: one-interface: A list is longer than one answer
/// Scenario: one-interface: Something changes between two parts
#[test]
fn nothing_is_lost_if_pages_change_between_two_parts() {
    // Each has the same nine pages, in an order of its own.
    for (what, list) in [("pages?in=teas&limit=2", "places"), ("find?words=tea&limit=2", "found")] {
        let (folder, agent, _) = nine();
        let server = folder.serve();
        let (found, last) = to_the_end(&server, &agent, what, each(list, "key"), |count| {
            disturb(&server, &agent, count, "teas/4")
        });
        let found = once(found, what);
        for rank in 1..10 {
            assert!(found.contains(&format!("teas/{rank}")), "{what} lost teas/{rank}: {found:?}");
        }
        assert_eq!((&last["complete"], last.get("next"), last.get("unreadable")), (&json!(true), None, None));
    }
}

#[test]
fn nothing_is_lost_from_the_trash_and_from_what_changed() {
    let (folder, agent, _) = nine();
    let server = folder.serve();
    for rank in 1..10 {
        trash(&server, &agent, &format!("teas/{rank}"), 1);
    }
    let (found, _) =
        to_the_end(&server, &agent, "trash?limit=2", each("pages", "key"), |count| match count {
            0 => trash(&server, &agent, "teas/new", 0),
            // The last one of the part before is brought back.
            1 => {
                _ = {
                    let mut change = commit("teas/6", &text(6), "proposed");
                    change["expected"][0]["version"] = json!(2);
                    server.post(&agent, "/v1/store/commit", &change).is(200)
                }
            }
            _ => _ = server.write(&agent, &format!("notes/{count}"), &json!(1), "proposed").is(200),
        });
    let wanted: Vec<_> = (1..10).map(|rank| format!("teas/{rank}")).collect();
    assert_eq!(once(found, "trash"), wanted);

    let (found, _) = to_the_end(&server, &agent, "changes?limit=3", each("changed", "key"), |count| {
        if count < 3 {
            server.write(&agent, &format!("late/{count}"), &json!(1), "proposed").is(200);
        } else {
            act(
                &server,
                &agent,
                "task.assign",
                &json!({"tasks": [{"name": "t", "title": "T", "goal": "G"}]}),
            )
            .is(200);
        }
    });
    let found = once(found, "changes");
    assert!(wanted.iter().all(|key| found.contains(key)), "{found:?}");
    assert!((0..3).all(|count| found.contains(&format!("late/{count}"))), "{found:?}");
    let some = look(&server, &agent, "changes?since=9&limit=1").is(200).json();
    assert_eq!(some["changed"].as_array().unwrap().len(), 1);
    assert!(some["changed"][0]["id"].is_string(), "{some}");
}

/// Scenario: one-interface: Something changes between two parts
#[test]
fn nothing_is_lost_from_the_rows_of_a_collection() {
    let view = |sort: Value, by: Value| json!({"name": "V", "layout": "table", "sort": sort, "by": by});
    let cases = [
        view(Value::Null, Value::Null),
        view(json!({"field": "rank", "down": true}), Value::Null),
        view(json!({"down": true}), Value::Null),
        view(json!({"field": "none"}), Value::Null),
        view(json!({"field": "rank"}), json!("state")),
    ];
    for view in cases {
        let (folder, agent, _) = nine();
        let server = folder.serve();
        // Someone described it, and no page has a value there. Without that, its name would be unknown.
        let data = json!({"format": 2, "properties": [{"id": "p-none", "field": "none"}], "views": []});
        let views = json!({"_artifact": {"title": "Views", "body": {"json": data}}});
        server.write(&agent, "teas/collection.views", &views, "proposed").is(200);
        let ask = |cursor: &Value| {
            let ask = json!({"in": "teas", "view": view, "limit": 2, "cursor": cursor});
            server.post(&agent, "/v1/ask/rows", &ask).is(200).json()
        };
        let mut part = ask(&Value::Null);
        assert_eq!((&part["complete"], &part["total"]), (&json!(false), &json!(9)), "{view}");
        let mut found = Vec::new();
        for count in 0.. {
            assert!(count < 20, "{view} has no end");
            let group = part["groups"].as_array().unwrap().iter().find(|group| group["count"] != 0).unwrap();
            let keys: Vec<_> = each("rows", "key")(group);
            let next = group["next"].clone();
            found.extend(keys.clone());
            if next.is_null() {
                break;
            }
            match count {
                // No number any more, so the property is of another kind and would be sorted in another way.
                0 => {
                    _ = server
                        .write(
                            &agent,
                            "teas/0",
                            &page("Tea", "---\nrank: first\nstate: open\n---\n\nx\n"),
                            "proposed",
                        )
                        .is(200)
                }
                1 => trash(&server, &agent, keys.last().unwrap(), 1),
                _ => {
                    _ = server.write(&agent, &format!("teas/x{count}"), &text(50 + count), "proposed").is(200)
                }
            }
            part = ask(&next);
        }
        let found = once(found, &view.to_string());
        for rank in 1..10 {
            assert!(found.contains(&format!("teas/{rank}")), "{view} lost teas/{rank}: {found:?}");
        }
    }
    // By its address, with the name of a view, and a view that is not there.
    let (folder, agent, _) = nine();
    let server = folder.serve();
    let rows = look(&server, &agent, "rows?in=teas&words=05").is(200).json();
    assert_eq!((&rows["groups"][0]["rows"][0]["key"], &rows["complete"]), (&json!("teas/5"), &json!(true)));
    assert_eq!(rows["groups"][0]["rows"][0]["fields"], json!({"rank": "5", "state": "open"}));
    look(&server, &agent, "rows?in=teas&view=Mine").refused(404, "unknown_name");
}

#[test]
fn nothing_is_lost_from_the_tasks_and_the_journal() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let assign = |title: &str| {
        let ask = json!({"tasks": [{"name": "t", "title": title, "goal": "G"}]});
        act(&server, &agent, "task.assign", &ask).is(200).json()["tasks"][0].as_str().unwrap().to_owned()
    };
    let tasks: Vec<_> = (0..7).map(|count| assign(&format!("T{count}"))).collect();
    let mut late = 0;
    let mut disturb = |_| {
        late += 1;
        assign(&format!("Late {late}"));
    };
    let (found, last) = to_the_end(&server, &agent, "tasks?limit=2", each("lines", "key"), &mut disturb);
    assert_eq!(found, tasks.iter().rev().cloned().collect::<Vec<_>>());
    assert_eq!(last["complete"], true);
    for rank in 1..8 {
        server.write(&agent, &format!("teas/{rank}"), &text(rank), "proposed").is(200);
    }
    let (found, last) = to_the_end(&server, &agent, "journal?limit=2", each("entries", "title"), |count| {
        server.write(&agent, &format!("late/{count}"), &text(50 + count), "proposed").is(200);
    });
    let wanted: Vec<_> = (1..8).rev().map(|rank| format!("Tea {rank:02}")).collect();
    assert_eq!((found, &last["complete"]), (wanted, &json!(true)));
}

#[test]
fn each_part_of_the_day_goes_on_by_itself() {
    let (folder, agent, person) = nine();
    let server = folder.serve();
    let day = look(&server, &person, "today?limit=2").is(200).json();
    assert_eq!((&day["complete"], &day["news"]["total"]), (&json!(false), &json!(9)));
    assert_eq!((&day["yes"]["complete"], &day["questions"]["complete"]), (&json!(true), &json!(true)));
    let mut found = Vec::new();
    let mut next = day["news"]["next"].clone();
    found.extend(each("list", "title")(&day["news"]));
    while let Some(cursor) = next.as_str() {
        server.write(&agent, &format!("late/{}", found.len()), &text(80), "proposed").is(200);
        let part = look(&server, &person, &format!("today?limit=2&cursor={cursor}")).is(200).json();
        assert!(part.get("yes").is_none(), "only the list that goes on is asked for: {part}");
        found.extend(each("list", "title")(&part["news"]));
        next = part["news"]["next"].clone();
    }
    let wanted: Vec<_> = (1..10).map(|rank| format!("Tea {rank:02}")).collect();
    assert_eq!(once(found, "news"), wanted);
}

/// Scenario: one-interface: The word belongs to another question
#[test]
fn a_word_to_go_on_fits_only_its_question() {
    let (folder, agent, _) = nine();
    let server = folder.serve();
    let part = look(&server, &agent, "find?words=tea&limit=2").is(200).json();
    let next = part["next"].as_str().unwrap();
    look(&server, &agent, &format!("find?words=tea&limit=5&cursor={next}")).is(200);
    for what in [
        "find?words=milk",
        "pages?in=teas",
        "trash?limit=2",
        "tasks?limit=2",
        "changes?limit=2",
        "journal?limit=2",
        "rows?in=teas",
    ] {
        for word in [next, "made-up", "00000000000000005b5d"] {
            let refused = look(&server, &agent, &format!("{what}&cursor={word}"));
            refused.refused(400, "wrong_cursor");
            assert!(refused.text().contains("without it"), "{}", refused.text());
        }
    }
    look(&server, &agent, "find?words=tea&limit=0").refused(400, "invalid");
    look(&server, &agent, "find?words=tea&limit=1000").refused(400, "invalid");
}

/// Scenario: one-interface: A page cannot be read
#[test]
fn a_list_names_what_nobody_can_read() {
    let (folder, agent, person) = nine();
    let file = folder.path.join("workspaces/acme/facts.db");
    let server = folder.serve();
    server.write(&agent, "teas/bad", &page("DAMAGED", "Tea"), "proposed").is(200);
    drop(server);
    // To open and close it puts everything into one file, whose bytes can go wrong.
    drop(AnyStore::open(&Address::Sqlite(file.clone()), system_clock().unwrap()).unwrap());
    let mut bytes = std::fs::read(&file).unwrap();
    let wanted = b"\"DAMAGED\"";
    let found: Vec<_> = (0..bytes.len()).filter(|at| bytes[*at..].starts_with(wanted)).collect();
    assert!(!found.is_empty(), "the page is not in the file");
    for at in found {
        bytes[at] = b'x';
    }
    std::fs::write(&file, bytes).unwrap();

    let server = folder.serve();
    let lists = [
        ("pages?in=teas", &agent),
        ("find?words=tea", &agent),
        ("trash", &agent),
        ("rows?in=teas", &agent),
        ("changes", &agent),
        ("journal", &agent),
        ("today", &person),
        ("tips", &agent),
    ];
    for (what, key) in lists {
        let told = look(&server, key, what).is(200).json();
        assert_eq!((&told["complete"], told.get("next")), (&json!(false), None), "{what}");
        assert_eq!(told["unreadable"][0]["key"], "teas/bad", "{what}: {told}");
        assert!(told["unreadable"][0]["problem"].as_str().unwrap().contains("damaged"), "{what}");
    }
    // It does not belong to these.
    for what in ["pages?in=notes", "tasks"] {
        assert_eq!(look(&server, &agent, what).is(200).json()["complete"], true, "{what}");
    }
}

/// This holds for each list that the description has, also for one that comes later.
#[test]
fn every_list_says_whether_it_is_complete() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    server.write(&person, "notes/shop", &page("Shop", "Milk"), "proposed").is(200);
    for what in [
        "agents",
        "changes",
        "favourites",
        "find?words=milk",
        "journal",
        "keys",
        "logins",
        "members",
        "page/made?key=notes/shop",
        "page/questions?page=notes/shop",
        "page/versions?key=notes/shop",
        "pages",
        "playbooks",
        "plugins",
        "rows",
        "runs",
        "tasks",
        "tips",
        "today",
        "tools",
        "trash",
    ] {
        let told = look(&server, &person, what).is(200).json();
        assert_eq!((&told["complete"], &told["upto"]), (&json!(true), &json!(1)), "{what}: {told}");
    }
}

/// Scenario: one-interface: Something changes between two parts
#[test]
fn nothing_is_lost_from_many_groups() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let number = |number: usize| page("Tea", &format!("---\nno: {number}\n---\n\nx\n"));
    for count in 1..=130 {
        server.write(&agent, &format!("teas/{count:03}"), &number(count), "proposed").is(200);
    }
    let ask = |cursor: &Value| {
        let view = json!({"name": "V", "layout": "board", "by": "no"});
        server
            .post(&agent, "/v1/ask/rows", &json!({"in": "teas", "view": view, "cursor": cursor}))
            .is(200)
            .json()
    };
    let first = ask(&Value::Null);
    let names = each("groups", "name");
    let mut groups = first["groups"].clone();
    assert_eq!((names(&first).len(), &first["complete"], &first["many"]), (100, &json!(false), &json!(131)));
    // The last group of this part goes away, and one comes that would turn the numbers into words.
    trash(&server, &agent, "teas/100", 1);
    server.write(&agent, "teas/new", &page("Tea", "---\nno: first\n---\n\nx\n"), "proposed").is(200);
    let second = ask(&first["next"]);
    assert_eq!(second.get("next"), None);
    groups.as_array_mut().unwrap().extend(second["groups"].as_array().unwrap().clone());
    let mut found: Vec<_> =
        groups.as_array().unwrap().iter().filter_map(|group| group["name"].as_str()).collect();
    found.retain(|name| *name != "first");
    let wanted: Vec<_> = (1..=130).map(|count| count.to_string()).collect();
    assert_eq!(found, wanted);
}

#[test]
fn nothing_is_lost_from_the_questions() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.write(&person, "notes/shop", &page("Shop", "Milk"), "supported").is(200);
    let ask = |words: &str| {
        let ask =
            json!({"page": {"key": "notes/shop", "version": 1}, "for": "agents/writer", "question": words});
        server.post(&person, "/v1/team/ask_page", &ask).is(200);
    };
    (0..5).for_each(|count| ask(&format!("Q{count}")));
    let what = "page/questions?page=notes/shop&limit=2";
    let (found, _) =
        to_the_end(&server, &person, what, each("questions", "text"), |count| ask(&format!("Late {count}")));
    assert_eq!(found, ["Q4", "Q3", "Q2", "Q1", "Q0"]);

    // The agent asks back, so each of these waits for the person, the oldest first.
    let day = |cursor: &str| look(&server, &person, &format!("today?limit=2{cursor}")).is(200).json();
    let mut waiting = Vec::new();
    let mut back = || {
        let task = json!({"tasks": [{"name": "t", "title": "T", "goal": "G"}]});
        let task = act(&server, &agent, "task.assign", &task).is(200).json()["tasks"][0].clone();
        let held = act(&server, &agent, "task.claim", &json!({"task": task})).is(200).json()["held"].clone();
        waiting.push(task);
        act(&server, &agent, "task.ask", &json!({"held": held, "question": "Which shop?"})).is(200);
    };
    (0..5).for_each(|_| back());
    let mut part = day("");
    let mut found: Vec<Value> = Vec::new();
    loop {
        found.extend(part["questions"]["list"].as_array().unwrap().iter().map(|one| one["key"].clone()));
        let Some(next) = part["questions"]["next"].as_str().map(str::to_owned) else { break };
        part = day(&format!("&cursor={next}"));
        assert!(part.get("news").is_none(), "{part}");
    }
    assert_eq!(found, waiting);
}

/// A collection whose properties somebody described: the word `stock` became `stock_g`, and `Later` stands before `Open`.
fn described(server: &Server, key: &str) {
    let front = |front: &str| page("Tea", &format!("---\n{front}\n---\n\nx\n"));
    for count in 1..=4 {
        server.write(key, &format!("teas/o{count}"), &front("stock: 5\nstatus: Open"), "proposed").is(200);
        server.write(key, &format!("teas/l{count}"), &front("stock_g: 5\nstatus: Later"), "proposed").is(200);
        let both = front(&format!("stock: 1\nstock_g: {}\nstatus: Open", count + 1));
        server.write(key, &format!("teas/u{count}"), &both, "proposed").is(200);
    }
    let data = json!({
        "format": 2,
        "properties": [
            {"id": "p-stock", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"},
            {"id": "p-status", "field": "status", "type": "status", "choices": [
                {"id": "c-later", "word": "Later"}, {"id": "c-open", "word": "Open"}]},
        ],
        "views": [{"id": "v-low", "name": "Low", "layout": "table",
            "sort": [{"property": "p-status"}, {"property": "p-stock", "down": true}],
            "only": {"property": "p-stock", "test": "over", "value": "3"}}],
    });
    let views = json!({"_artifact": {"title": "Views", "body": {"json": data}}});
    server.write(key, "teas/collection.views", &views, "proposed").is(200);
}

/// Scenario: one-interface: Something changes between two parts
#[test]
fn nothing_is_lost_from_a_described_collection() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    described(&server, &agent);
    let rows = |more: &str| look(&server, &agent, &format!("rows?in=teas&view=Low&limit=3{more}"));
    let keys = |part: &Value| each("rows", "key")(part);
    let first = rows("").is(200).json();
    assert_eq!((&first["complete"], &first["view"]["id"]), (&json!(false), &json!("v-low")));
    assert_eq!(first["collection"]["properties"][0]["name"], "Stock left");

    // The order of the choices counts. The last page changes, so it would stand behind all others now.
    let mut found = keys(&first["groups"][0]);
    assert_eq!(found, ["teas/l1", "teas/l2", "teas/l3"]);
    let mut change = commit("teas/l3", &page("Tea", "---\nstock: 4\nstatus: Open\n---\n\nx\n"), "proposed");
    change["expected"][0]["version"] = json!(1);
    server.post(&agent, "/v1/store/commit", &change).is(200);
    let mut next = first["groups"][0]["next"].clone();
    while let Some(cursor) = next.as_str() {
        let part = rows(&format!("&cursor={cursor}")).is(200).json();
        assert!(part.get("unclear").is_none(), "{part}");
        found.extend(keys(&part["groups"][0]));
        next = part["groups"][0]["next"].clone();
    }
    found.retain(|key| key != "teas/l3");
    assert_eq!(found, ["teas/l1", "teas/l2", "teas/l4", "teas/o1", "teas/o2", "teas/o3", "teas/o4"]);

    // Those of which nobody can say it go on by themselves, also if the last one goes.
    let unclear = &first["unclear"];
    assert_eq!((&unclear["count"], keys(unclear).len()), (&json!(4), 3));
    trash(&server, &agent, "teas/u3", 1);
    let cursor = unclear["next"].as_str().unwrap();
    let part = rows(&format!("&cursor={cursor}")).is(200).json();
    assert_eq!(keys(&part["unclear"]), ["teas/u4"]);
    assert_eq!((&part["groups"], &part["complete"]), (&json!([]), &json!(true)));

    // With another order of the choices the word fits no more.
    let act_on = |saw: u64, what: Value| {
        act(&server, &agent, "collection.change", &json!({"in": "teas", "saw": saw, "what": what})).is(200);
    };
    act_on(1, json!({"add_choice": {"property": "p-status", "word": "Never"}}));
    rows(&format!("&cursor={cursor}")).refused(400, "wrong_cursor");
}

/// Scenario: collection-views: A property was removed
#[test]
fn rows_of_a_view_that_nobody_can_answer_are_not_complete() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    described(&server, &agent);
    let remove = json!({"in": "teas", "saw": 1, "what": {"remove": {"property": "p-stock"}}});
    act(&server, &agent, "collection.change", &remove).is(200);
    let rows = look(&server, &agent, "rows?in=teas&view=Low").is(200).json();
    assert_eq!(
        (&rows["groups"], &rows["total"], &rows["complete"]),
        (&json!([]), &Value::Null, &json!(false))
    );
    assert_eq!(rows["gone"][0]["by"]["agent"], "agents/writer");
    assert!(rows["gone"][0]["message"].as_str().unwrap().contains("Stock left"), "{rows}");
    let ask = json!({"in": "teas", "view": rows["view"], "without": true});
    let rows = server.post(&agent, "/v1/ask/rows", &ask).is(200).json();
    assert_eq!((&rows["groups"][0]["count"], &rows["complete"]), (&json!(12), &json!(true)));
}

/// The design has the sign of a page before each line, and it is the same one as at the side.
#[test]
fn today_and_the_journal_show_the_sign_of_a_page() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let leaf = page("Leaf", "---\nicon: 🍃\n---\n\nx\n");
    server.write(&agent, "teas/leaf", &leaf, "proposed").is(200);
    server.write(&agent, "teas/plain", &page("Plain", "x"), "proposed").is(200);
    let prices =
        json!({"_artifact": {"title": "Prices", "body": {"table": {"columns": ["a"], "rows": [["1"]]}}}});
    server.write(&agent, "teas/prices", &prices, "proposed").is(200);

    let at_the_side = look(&server, &person, "pages?in=teas").is(200).json();
    let side = |title: &str| {
        let line = at_the_side["places"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["page"]["title"] == title)
            .unwrap();
        let line = &line["page"];
        let mut look = json!({});
        for name in ["icon", "table"] {
            if !line[name].is_null() {
                look[name] = line[name].clone();
            }
        }
        look
    };
    assert_eq!((side("Leaf"), side("Prices")), (json!({"icon": "🍃"}), json!({"table": true})));
    let wanted = |title: &str| match title {
        "Leaf" => json!({"teas/leaf": side("Leaf")}),
        "Prices" => json!({"teas/prices": side("Prices")}),
        _ => Value::Null,
    };
    let check = |lines: &Value, what: &str| {
        let lines = lines.as_array().unwrap();
        for title in ["Leaf", "Plain", "Prices"] {
            let line = lines.iter().find(|one| one["title"] == title);
            let line = line.unwrap_or_else(|| panic!("{what} has no {title}: {lines:?}"));
            assert_eq!(line["looks"], wanted(title), "{title} in {what}");
        }
    };
    let day = look(&server, &person, "today").is(200).json();
    check(&day["news"]["list"], "news");
    check(&look(&server, &person, "journal").is(200).json()["entries"], "journal");

    // What was approved and changed needs a yes again.
    for (name, artifact) in [("leaf", &leaf), ("plain", &page("Plain", "x")), ("prices", &prices)] {
        let key = format!("teas/{name}");
        let yes = json!({"key": key, "saw": 1, "act": "approve", "text": "yes"});
        server.post(&person, "/v1/team/review", &yes).is(200);
        let mut changed = artifact.clone();
        if name == "prices" {
            changed["_artifact"]["body"]["table"]["rows"] = json!([["2"]]);
        } else {
            let text = artifact["_artifact"]["body"]["markdown"].as_str().unwrap();
            changed["_artifact"]["body"]["markdown"] = json!(format!("{text}More\n"));
        }
        let mut change = commit(&key, &changed, "proposed");
        change["expected"][0]["version"] = json!(1);
        server.post(&agent, "/v1/store/commit", &change).is(200);
    }
    let day = look(&server, &person, "today").is(200).json();
    check(&day["yes"]["list"], "yes");
}
