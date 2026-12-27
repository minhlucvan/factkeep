//! A person asks under a page, and an agent answers: with its tools, or in a folder with the command line.

use serde_json::{Value, json};

use crate::client::{Folder, Server};
use crate::commands::{Someone, text};
use crate::keys::origin;
use crate::people::sign_in;

const PAGE: &str = "notes/weekly";

struct Asked {
    server: Server,
    ana: String,
    reader: String,
    question: Value,
    folder: Folder,
}

fn page(server: &Server, key: &str, name: &str, words: &str) {
    let page = json!({"_artifact": {"title": name, "body": {"markdown": words}}});
    server.write(key, name, &page, "supported").is(200);
}

fn asked() -> Asked {
    let folder = Folder::new();
    let reader = folder.key("acme", "agents/reader", "work").1;
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    page(&server, &ana, PAGE, "Sales fell.");
    page(&server, &ana, "notes/shop", "Closed for a week.");
    let ask = json!({"page": {"key": PAGE, "version": 1}, "for": "agents/reader", "question": "Why did sales fall?"});
    server.post(&reader, "/v1/team/ask_page", &ask).refused(400, "invalid");
    let question = server.post(&ana, "/v1/team/ask_page", &ask).is(200).json()["question"].clone();
    Asked { server, ana, reader, question, folder }
}

impl Asked {
    fn under(&self) -> Value {
        let found = self.server.post(&self.ana, "/v1/team/under", &json!({"page": PAGE})).is(200).json();
        found["questions"][0].clone()
    }
}

/// Scenario: page-questions: A person asks
#[test]
fn an_agent_answers_with_its_tools() {
    let all = asked();
    let claimed = all.server.tool(&all.reader, "claim", &json!({})).unwrap();
    assert_eq!(claimed["goal"], "Why did sales fall?", "{claimed}");
    assert_eq!(
        (&claimed["inputs"][0]["key"], &claimed["inputs"][0]["markdown"]),
        (&json!(PAGE), &json!("Sales fell."))
    );
    let how = claimed["hand_in"].as_str().unwrap();
    assert!(how.contains("reply") && !how.contains("push"), "{how}");

    let reply = |pages: Value| json!({"held": claimed["held"], "do": "reply", "text": "The shop was closed.", "rests_on": pages});
    let refused = all.server.tool(&all.reader, "hold", &reply(json!(["notes/none@1"]))).unwrap_err();
    assert!(refused["message"].as_str().unwrap().contains("`notes/none`"), "{refused}");
    all.server.tool(&all.reader, "hold", &reply(json!(["notes/shop@1"]))).unwrap();
    let shown = all.under();
    assert_eq!((&shown["question"], &shown["stage"]), (&all.question, &json!("done")), "{shown}");
    assert_eq!(shown["answer"]["text"], "The shop was closed.");
    assert_eq!(shown["answer"]["rests_on"], json!([{"key": "notes/shop", "version": 1}]));
}

#[test]
fn an_agent_answers_in_a_folder() {
    let all = asked();
    let someone = Someone::logged_in(&all.server, &all.reader);
    // The order for the next task must not end a question as it ends other work.
    let order = text(&someone.run(&["start", "next"]));
    assert!(order.contains("a question"), "{order}");
    let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
    let folder = std::path::Path::new(&folder);
    let task = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    for part in ["Why did sales fall?", "factkeep reply", "`notes/weekly`, version 1"] {
        assert!(task.contains(part), "{part} is not in {task}");
    }
    assert!(!task.contains("push --done"), "{task}");
    // An agent that only sees may not ask, so nobody is told to.
    assert!(!task.contains("factkeep ask"), "{task}");
    assert!(task.contains("If only a person can decide, say so in the answer"), "{task}");
    std::fs::create_dir_all(folder.join("scratch")).unwrap();
    std::fs::write(folder.join("scratch/answer.md"), "The shop was closed.\n").unwrap();
    let args = ["reply", "scratch/answer.md", "--rests-on", "notes/shop@1", "--rests-on", "notes/weekly@1"];
    let done = someone.run_in(folder, &args);
    assert!(done.status.success(), "{}", text(&done));
    assert_eq!(all.under()["answer"]["text"], "The shop was closed.");
}

/// Scenario: page-questions: It becomes work
#[test]
fn whoever_gets_the_work_reads_the_answer() {
    let all = asked();
    let claimed = all.server.tool(&all.reader, "claim", &json!({})).unwrap();
    let reply = json!({"held": claimed["held"], "do": "reply", "text": "Closed for a week.", "rests_on": []});
    all.server.tool(&all.reader, "hold", &reply).unwrap();
    let saw = all.under()["version"].clone();
    let work = |title: &str| json!({"question": all.question, "saw": saw, "for": "agents/reader", "title": title, "goal": "Write it down"});
    let first = all.server.post(&all.ana, "/v1/team/make_work", &work("One")).is(200).json();
    all.server.post(&all.ana, "/v1/team/make_work", &work("Two")).is(200);
    assert_eq!(all.under()["work"][0], first["key"]);

    let claimed = all.server.tool(&all.reader, "claim", &json!({})).unwrap();
    let answer = claimed["inputs"][1].to_string();
    for part in ["Why did sales fall?", "Closed for a week.", "agents/reader"] {
        assert!(answer.contains(part), "{part} is not in {answer}");
    }
    let someone = Someone::logged_in(&all.server, &all.reader);
    let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
    let folder = std::path::Path::new(&folder);
    let task = std::fs::read_to_string(folder.join("TASK.md")).unwrap();
    let place = task.split('`').find(|part| part.starts_with("inputs/sys/")).unwrap();
    let answer = std::fs::read_to_string(folder.join(place)).unwrap();
    assert!(answer.contains("Closed for a week.") && !answer.contains("_task"), "{answer}");

    let keep =
        json!({"question": all.question, "saw": saw, "page": 1, "text": "Sales fell: we were closed."});
    let kept = all.server.post(&all.ana, "/v1/team/keep", &keep).is(200).json();
    assert_eq!(kept, json!({"key": PAGE, "version": 2}));
    let close = json!({"question": all.question, "saw": saw});
    all.server.post(&all.ana, "/v1/team/close", &close).is(200);
    assert_eq!(all.under(), Value::Null);
}

/// Scenario: page-questions: A person says no
#[test]
fn a_result_waits_for_a_yes_over_every_way_in() {
    let all = asked();
    let task = json!({"name": "write", "title": "Write", "goal": "Do it", "for": "agents/writer", "needs_yes": true});
    all.server.tool(&all.ana, "assign", &json!({"tasks": [task]})).unwrap();
    let writer = all.folder.key("acme", "agents/writer", "work").1;
    let claimed = all.server.tool(&writer, "claim", &json!({})).unwrap();
    assert!(claimed["hand_in"].as_str().unwrap().contains("approve"), "{claimed}");
    let push = |more: Value| {
        let mut push = json!({"held": claimed["held"], "note": "x", "done": true});
        push.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        all.server.tool(&writer, "push", &push)
    };
    assert_eq!(push(json!({})).unwrap_err()["code"], "invalid");
    let plan = json!({"documents": [{"key": "notes/plan", "title": "Plan", "markdown": "Short"}]});
    let draft = push(plan).unwrap()["written"][0].clone();
    let board = all.server.post(&all.ana, "/v1/team/board", &json!({"for": "agents/writer"})).json();
    assert_eq!(board["lines"][0]["decide"], json!([draft]), "{board}");

    let judge = |act: &str| json!({"key": draft["key"], "saw": 1, "act": act, "text": "Too short"});
    all.server.post(&writer, "/v1/team/review", &judge("approve")).refused(403, "forbidden");
    let said = all.server.post(&all.ana, "/v1/team/review", &judge("refuse")).is(200).json();
    assert_eq!(said["opened_tasks"], json!([claimed["held"]["task"]]), "{said}");

    let someone = Someone::logged_in(&all.server, &writer);
    let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
    let task = std::fs::read_to_string(std::path::Path::new(&folder).join("TASK.md")).unwrap();
    for part in ["Too short", "A person must approve", "inputs/notes/plan.md"] {
        assert!(task.contains(part), "{part} is not in {task}");
    }
}

/// Scenario: page-questions: It goes into the page
#[test]
fn an_answer_goes_below_every_byte_of_its_page() {
    let folder = Folder::new();
    let reader = folder.key("acme", "agents/reader", "work").1;
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    // Longer than the words of a task may be.
    let old = format!("\n---\nweek:  7 # so\n---\n* one\n\n\n{}\n\n+ two  \n", "Many words. ".repeat(20_000));
    page(&server, &ana, PAGE, &old);
    page(&server, &ana, "notes/shop", "Closed for a week.");
    let cookie = sign_in(&server, &ana);
    let ask = |path: &str, body: Value| {
        let from = origin(&server.address);
        let headers = [("Cookie", cookie.as_str()), from[0], ("Content-Type", "application/json")];
        server.ask("POST", path, &headers, body.to_string().as_bytes())
    };
    let question = |version: u64| {
        let ask =
            json!({"page": {"key": PAGE, "version": version}, "for": "agents/reader", "question": "Why?"});
        let question = server.post(&ana, "/v1/team/ask_page", &ask).is(200).json()["question"].clone();
        let held = server.tool(&reader, "claim", &json!({})).unwrap()["held"].clone();
        let reply =
            json!({"held": held, "do": "reply", "text": "It was **shut**.\n", "rests_on": ["notes/shop@1"]});
        server.tool(&reader, "hold", &reply).unwrap();
        question
    };
    let under = || ask("/api/page/under", json!({"page": PAGE})).is(200).json()["questions"][0].clone();
    let keep = |question: &Value, version: u64, page: u64| {
        let what = json!({"key": PAGE, "page": page, "question": question, "saw": version});
        ask("/api/page/keep", what)
    };
    let first = question(1);
    let shown = under();
    assert_eq!((&shown["question"], &shown["kept"]), (&first, &Value::Null), "{shown}");
    assert_eq!(shown["doc"]["content"][0]["type"], "paragraph", "{shown}");
    let version = shown["version"].as_u64().unwrap();
    assert_eq!(keep(&first, version, 1).is(200).json(), json!({"key": PAGE, "version": 2}));
    let read = || {
        let got = server.post(&ana, "/v1/store/get", &json!({"keys": [PAGE]})).is(200).json();
        got["records"][0]["fact"].clone()
    };
    let fact = read();
    assert_eq!(fact["value"]["_artifact"]["body"]["markdown"], format!("{old}\nIt was **shut**.\n"));
    assert_eq!(fact["rests_on"], json!([{"key": "notes/shop", "version": 1}]));
    assert_eq!(under()["kept"], 2, "so that nobody puts it there twice");
    // Someone who read an older version hears of the newer one.
    assert_eq!(keep(&first, version, 1).status, 409);
    assert_eq!(keep(&json!("sys/tasks/none"), 1, 2).status, 400);

    let open = json!({"_artifact": {"title": "x", "body": {"markdown": "```\ncode"}}});
    let push = json!({"artifacts": [{"key": PAGE, "saw": 2, "artifact": open}]});
    server.post(&ana, "/v1/team/push", &push).is(200);
    let second = question(3);
    let version = under()["version"].as_u64().unwrap();
    keep(&second, version, 3).refused(400, "no_room");
    assert_eq!(read()["value"]["_artifact"]["body"]["markdown"], "```\ncode");
}
