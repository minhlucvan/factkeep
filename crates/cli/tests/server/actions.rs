//! The described way to change something: one address for each action.

use std::io::Write as _;
use std::time::Duration;

use serde_json::{Value, json};

use crate::bundles::{BEST, Shop, TOOL};
use crate::client::{Answer, Folder, Server};
use crate::commands::Someone;
use crate::playbooks::{BOOK, SCOPE, Sales};

/// Asks for an action, as a program that has a name.
pub fn act(server: &Server, key: &str, action: &str, ask: &Value) -> Answer {
    let bearer = format!("Bearer {key}");
    let headers = [("Authorization", bearer.as_str()), ("X-Factkeep-Instance", "run-1")];
    server.ask("POST", &format!("/v1/do/{action}"), &headers, ask.to_string().as_bytes())
}

/// What an action did. Its commit is the newest one that there is.
#[track_caller]
fn done(server: &Server, key: &str, action: &str, ask: &Value) -> Value {
    let done = act(server, key, action, ask).is(200).json();
    assert_eq!(done["commit"], newest(server, key), "{action}: {done}");
    done
}

fn newest(server: &Server, key: &str) -> Value {
    server.post(key, "/v1/store/changed", &json!({"after": 0, "limit": 1})).is(200).json()["last"].clone()
}

fn task(name: &str) -> Value {
    json!({"name": name, "title": format!("Do {name}"), "goal": "Write it down"})
}

/// Scenario: one-interface: Someone may not do it
///
/// This holds for each action that the description has, also for one that comes later.
#[test]
fn a_role_is_looked_at_before_anything_else() {
    let folder = Folder::new();
    let key = |name: &str, role: &str| folder.key("acme", name, role).1;
    let (reader, worker) = (key("people/guest", "read"), key("people/bo", "work"));
    let server = folder.serve();
    let said = server.ask("GET", "/v1/openapi.json", &[], b"").is(200).json();
    let mut looked = 0;
    for (path, route) in said["paths"].as_object().unwrap() {
        if !path.starts_with("/v1/do/") {
            continue;
        }
        let needed = route["post"]["x-role"].as_str().unwrap();
        let too_low: &[&str] = match needed {
            "read" => &[],
            "work" => &[&reader],
            _ => &[&reader, &worker],
        };
        for key in too_low {
            // Neither the wrong words nor a body that never ends are looked at.
            server.with(key, "POST", path, b"no json").refused(403, "forbidden");
            let mut stream = server.connect();
            let head = format!(
                "POST {path} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {key}\r\nContent-Length: 1000\r\n\r\n{{",
                server.address
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let answer = Answer::read(stream, false).expect("no answer within five seconds");
            answer.refused(403, "forbidden");
            let message = answer.json()["message"].as_str().unwrap().to_owned();
            assert!(message.contains(&format!("this needs {needed}")), "{path}: {message}");
        }
        looked += 1;
    }
    assert!(looked >= 12, "only {looked} actions are described");
}

#[test]
fn a_task_from_its_beginning_to_its_end() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let made = done(&server, &person, "task.assign", &json!({"tasks": [task("one")]}));
    let key = made["tasks"][0].clone();

    let claimed = done(&server, &agent, "task.claim", &json!({"task": key}));
    assert_eq!((&claimed["held"]["task"], &claimed["task"]["title"]), (&key, &json!("Do one")));
    let renewed = done(&server, &agent, "task.renew", &json!({"held": claimed["held"], "minutes": 60}));
    assert!(renewed["until"].as_str() > claimed["task"]["state"]["claimed"]["until"].as_str(), "{renewed}");
    // A shorter answer, since the task was read with the claim.
    assert!(renewed.get("task").is_none(), "{renewed}");
    let asked = json!({"held": renewed["held"], "question": "Which month?"});
    let line = done(&server, &agent, "task.ask", &asked);
    assert_eq!(line["key"], key);
    let answer = json!({"task": key, "saw": line["version"], "text": "May"});
    done(&server, &person, "task.answer", &answer);

    let claimed = done(&server, &agent, "task.claim", &json!({}));
    let back = json!({"held": claimed["held"], "note": "Half is done"});
    assert_eq!(done(&server, &agent, "task.give_up", &back)["state"], "open");

    let claimed = done(&server, &agent, "task.claim", &json!({}));
    let fact = json!({"key": "sales/may", "set": {"value": 7, "kind": "observed"}});
    let mut push = json!({"held": claimed["held"], "facts": [fact], "note": "Counted", "done": true});
    let pushed = done(&server, &agent, "task.hand_in", &push);
    assert_eq!(pushed["written"], json!([{"key": "sales/may", "version": 1}]));
    // The claim is over, and the refusal is the one of the older way.
    let refused = act(&server, &agent, "task.hand_in", &push);
    refused.refused(409, "lost");
    assert_eq!(refused.json(), server.post(&agent, "/v1/team/push", &push).json());

    // Nothing is ready, so there is nothing but the commit.
    let nothing = done(&server, &agent, "task.claim", &json!({}));
    assert_eq!(nothing.as_object().unwrap().len(), 1, "{nothing}");

    // Whoever may only propose hears no if they ask for more, and nothing is written.
    let before = newest(&server, &agent);
    push = json!({"facts": [{"key": "sales/june", "set": {"value": 1, "kind": "observed", "status": "approved"}}]});
    act(&server, &agent, "task.hand_in", &push).refused(403, "forbidden");
    let many: Vec<Value> = (0..201).map(|number| task(&format!("t{number}"))).collect();
    act(&server, &person, "task.assign", &json!({"tasks": many})).refused(400, "invalid");
    assert_eq!(newest(&server, &agent), before);
}

#[test]
fn a_claim_needs_the_name_of_a_program() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    server.post(&agent, "/v1/do/task.assign", &json!({"tasks": [task("one")]})).is(200);
    let refused = server.with(&agent, "POST", "/v1/do/task.claim", b"{}");
    refused.refused(400, "invalid");
    assert!(refused.text().contains("X-Factkeep-Instance"), "{}", refused.text());
}

#[test]
fn a_run_is_started_skipped_and_stopped() {
    let sales = Sales::approved();
    let (server, person) = (&sales.server, sales.person.as_str());
    let works_on = json!({"notes": "sales/blue-cafe/notes", "offer": "sales/blue-cafe/offer"});
    let start = json!({"playbook": "win", "scope": SCOPE, "works_on": works_on, "why": "They asked"});
    let started = done(server, &sales.writer, "run.start", &start);
    assert_eq!(started["playbook"], json!({"key": BOOK, "version": 1}));
    let run = started["run"].clone();
    let skip = json!({"run": run, "step": "research", "why": "We know them"});
    let skipped = done(server, person, "run.skip", &skip);
    assert_eq!(skipped["run"], run);
    // The steps are read with the run.
    assert!(skipped.get("steps").is_none(), "{skipped}");
    let stopped = done(server, person, "run.stop", &json!({"run": run, "why": "They closed"}));
    assert_eq!(stopped["stage"], "stopped");
    act(server, person, "run.stop", &json!({"run": "runs/none", "why": "x"})).refused(404, "not_found");
}

#[test]
fn a_tool_is_asked() {
    let mut shop = Shop::new();
    shop.computer = Someone::logged_in(&shop.server, &shop.ana);
    shop.hand_in(None, "", BEST);
    shop.judge(1, "approve");
    let ask = json!({"tool": TOOL, "question": "What sold best?"});
    let asked = done(&shop.server, &shop.planner, "tool.ask", &ask);
    assert_eq!((&asked["tool"], &asked["stage"]), (&json!(TOOL), &json!("ready")));
    // The answer is a read of its own.
    assert!(asked["task"].is_string() && asked.get("value").is_none(), "{asked}");
    let triggered = done(&shop.server, &shop.planner, "tool.trigger", &json!({"bundles": {}}));
    assert_eq!(triggered["asked"], json!([]));
}

/// Scenario: properties: Words become numbers
///
/// A program changes a collection as a person does. What comes of it is tried first.
#[test]
fn a_collection_is_changed() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let reader = folder.key("acme", "people/guest", "read").1;
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "Ash", "body": {"markdown": "---\nstock: about 5\n---\n"}}});
    server
        .post(&agent, "/v1/team/push", &json!({"artifacts": [{"key": "teas/ash", "artifact": page}]}))
        .is(200);
    let what = json!({"type": {"property": "field:stock", "type": "number"}});
    // The table refuses a reader, and not only the write at the end.
    let refused =
        act(&server, &reader, "collection.change", &json!({"in": "teas", "try": true, "what": what}));
    refused.refused(403, "forbidden");
    assert!(refused.text().contains("this needs work"), "{}", refused.text());
    let before = newest(&server, &agent);
    let tried = done(&server, &agent, "collection.change", &json!({"in": "teas", "try": true, "what": what}));
    let fit = json!({"type": "number", "pages": 1, "unfit": 1, "both": 0});
    assert_eq!(
        (&tried["tried"], &tried["after"], &tried["commit"]),
        (&json!(true), &fit, &before),
        "{tried}"
    );
    assert!(tried.get("saw").is_none() && tried.get("collection").is_none(), "{tried}");
    let set = done(&server, &agent, "collection.change", &json!({"in": "teas", "what": what}));
    assert_eq!((&set["saw"], &set["after"], set["commit"] == before), (&json!(1), &fit, false), "{set}");
    assert_eq!(set["collection"]["properties"][0]["type"], "number");
    act(&server, &agent, "collection.change", &json!({"in": "teas", "what": what})).refused(409, "conflict");
    // Exactly one change at a time, and nothing that nobody knows.
    for (odd, code) in [
        (json!({"in": "teas", "saw": 1}), "invalid"),
        (json!({"in": "teas", "saw": 1, "what": {}}), "invalid"),
        (
            json!({"in": "teas", "saw": 1, "what": {"remove": {"property": "stock"}, "type": {"property": "stock"}}}),
            "invalid",
        ),
        (json!({"in": "teas", "saw": 1, "what": {"eat": {"property": "stock"}}}), "unknown_name"),
        (json!({"in": "teas", "saw": 1, "colour": 1, "what": what}), "unknown_name"),
    ] {
        act(&server, &agent, "collection.change", &odd).refused(400, code);
    }
}

#[test]
fn an_action_that_does_not_exist() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    server.post(&agent, "/v1/do/task.eat", &json!({})).refused(404, "unknown_name");
    server.with(&agent, "GET", "/v1/do/task.assign", b"").is(405);
    server
        .post(&agent, "/v1/do/task.assign", &json!({"tasks": [], "colour": 1}))
        .refused(400, "unknown_name");
}

/// Scenario: team-day: Two people
#[test]
fn a_person_says_what_they_have_seen() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    // Whoever only reads has a day too.
    let bo = folder.key("acme", "people/bo", "read").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    for name in ["one", "two", "three"] {
        let page = json!({"_artifact": {"title": name, "body": {"markdown": "Words"}}});
        server.write(&writer, &format!("notes/{name}"), &page, "proposed").is(200);
    }
    let day = |key: &str| crate::reads::look(&server, key, "today").is(200).json();
    let left = || (day(&bo)["news"]["total"].clone(), day(&ana)["news"]["total"].clone());
    let upto = day(&bo)["upto"].clone();
    let before = newest(&server, &writer);
    done(&server, &bo, "page.seen", &json!({"upto": upto, "page": "notes/one"}));
    assert_eq!(left(), (json!(2), json!(3)));
    done(&server, &bo, "page.seen", &json!({"upto": upto}));
    assert_eq!(left(), (json!(0), json!(3)));
    assert_eq!(newest(&server, &writer), before, "what someone has seen is no fact");

    act(&server, &bo, "page.seen", &json!({"upto": 9_999})).refused(404, "unknown_commit");
    act(&server, &writer, "page.seen", &json!({"upto": upto})).refused(400, "invalid");
}
