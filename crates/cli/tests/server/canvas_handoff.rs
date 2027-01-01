//! The page from a canvas over the server's own routes: the page, its pin and stale state, approval and tasks.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::reads::look;

const CANVAS: &str = "canvases/launch";
const PAGE: &str = "plans/launch";

struct Desk {
    server: Server,
    ana: String,
    bo: String,
    writer: String,
    reader: String,
    _folder: Folder,
}

fn at(x: f64, y: f64, width: f64, height: f64) -> Value {
    json!({"x": x, "y": y, "width": width, "height": height})
}

fn sticky(id: &str, text: &str) -> Value {
    json!({"id": id, "at": at(0.0, 0.0, 220.0, 120.0), "kind": {"sticky": {"text": text}}})
}

fn inside(id: &str, text: &str, frame: &str) -> Value {
    json!({"id": id, "frame": frame, "at": at(0.0, 0.0, 220.0, 120.0), "kind": {"sticky": {"text": text}}})
}

fn frame(id: &str, title: &str) -> Value {
    json!({"id": id, "at": at(0.0, 0.0, 400.0, 300.0), "kind": {"frame": {"title": title}}})
}

fn artifact(elements: Vec<Value>) -> Value {
    json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": elements}}}})
}

fn desk() -> Desk {
    let folder = Folder::new();
    let key = |name: &str, role: &str| folder.key("acme", name, role).1;
    let (ana, bo, writer, reader) = (
        key("people/ana", "manage"),
        key("people/bo", "work"),
        key("agents/writer", "work"),
        key("people/guest", "read"),
    );
    let server = folder.serve();
    server
        .write(
            &ana,
            CANVAS,
            &artifact(vec![
                frame("f1", "Launch"),
                inside("s1", "Who is it for?", "f1"),
                inside("s2", "Price is unclear?", "f1"),
                sticky("s3", "Elsewhere"),
            ]),
            "supported",
        )
        .is(200);
    Desk { server, ana, bo, writer, reader, _folder: folder }
}

impl Desk {
    fn page_ask(&self, key: &str) -> Value {
        json!({"canvas": {"key": CANVAS, "version": 1}, "elements": ["s1", "s2"], "page": {"key": key, "title": "Launch plan", "view": "plan"}})
    }

    fn make_plan(&self, key: &str) -> Value {
        act(&self.server, &self.ana, "canvas.page", &self.page_ask(key)).is(200).json()
    }

    fn page(&self, by: &str, key: &str) -> Value {
        look(&self.server, by, &format!("page?key={}", key.replace('/', "%2F"))).is(200).json()
    }

    fn artifact(&self, by: &str, key: &str) -> Value {
        self.server.get_once(by, &format!("/api/artifact?key={}", key.replace('/', "%2F"))).is(200).json()
    }

    fn app_page(&self, by: &str, key: &str) -> Value {
        self.server.get_once(by, &format!("/api/page?key={}", key.replace('/', "%2F"))).is(200).json()
    }

    fn canvas(&self, by: &str) -> Value {
        look(&self.server, by, "canvas?key=canvases%2Flaunch").is(200).json()
    }

    fn push_canvas(&self, saw: u64, elements: Vec<Value>) -> Answer {
        self.server.post(
            &self.ana,
            "/v1/team/push",
            &json!({"artifacts": [{"key": CANVAS, "saw": saw, "artifact": artifact(elements)}]}),
        )
    }
}

/// Scenario: canvas-handoff: New page from the canvas
/// Scenario: canvas-handoff: The page pins the canvas
/// Scenario: canvas-handoff: The canvas and the page link
/// Scenario: canvas-handoff: The plan page shows the plan
/// Scenario: canvas-handoff: No plan overlay
/// Scenario: canvas-handoff: The page says where it came from
/// Scenario: canvas-handoff: A reader opens the page
#[test]
fn a_page_from_a_canvas_opens_as_an_ordinary_page_with_a_pin() {
    let desk = desk();
    let made = describe(&desk, &desk.page_ask(PAGE));
    assert_eq!((&made["page"]["key"], &made["page"]["version"]), (&json!(PAGE), &json!(1)));
    assert_eq!(made["canvas"], json!({"key": CANVAS, "version": 1}));
    assert_eq!(made["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!(made["view"], json!("plan"));
    assert_eq!((&made["stale"], &made["canvas_newest"]), (&json!(false), &json!(1)));
    assert_eq!(&made["approved"], &Value::Null);
    assert_eq!(made["tasks"], json!([]));

    // The page read at its normal address says where it came from, with its plan content and no canvas body.
    let page = desk.page(&desk.reader, PAGE);
    let text = page["text"]["markdown"].as_str().unwrap();
    for heading in [
        "## Goal",
        "## What we know",
        "## Approach",
        "## Open questions",
        "## Sources",
        "## Tasks",
        "## Human check",
    ] {
        assert!(text.contains(heading), "the plan page shows {heading}: {text}");
    }
    assert!(text.contains("From the canvas [Launch sketch](/w/canvases/launch?v=1) at version 1."), "{text}");
    assert!(text.contains("Elements used: f1, s1, s2."), "{text}");
    assert!(text.contains("Page view: plan."), "{text}");
    let handoff = &page["handoff"];
    assert_eq!(handoff["view"], json!("plan"));
    assert_eq!(handoff["canvas"], json!({"key": CANVAS, "version": 1}));
    assert_eq!(handoff["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!((&handoff["stale"], &handoff["canvas_newest"]), (&json!(false), &json!(1)));
    assert_eq!(&handoff["approved"], &Value::Null);
    assert_eq!(page["review"]["handoff"], *handoff, "the review shape carries the same handoff");
    // No plan overlay: the page is an ordinary Markdown page at its own address, with the canvas nowhere in it.
    assert_eq!(page["review"]["kind"], json!("document"));
    assert!(page["review"].get("canvas").is_none(), "the plan page is no canvas overlay");
    let opened = desk.app_page(&desk.reader, PAGE);
    assert_eq!((&opened["key"], &opened["version"]), (&json!(PAGE), &json!(1)));
    assert_eq!(opened["handoff"]["view"], json!("plan"));
    assert!(opened.get("canvas").is_none());
    let reviewed = desk.artifact(&desk.reader, PAGE);
    assert_eq!(reviewed["kind"], json!("document"));
    assert!(reviewed.get("canvas").is_none());
    assert_eq!(reviewed["handoff"]["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!(reviewed["moved"], json!([]));
    assert!(reviewed.get("cites").is_none() || reviewed["cites"] == json!([]));

    // The canvas links to the page, and both links resolve.
    let canvas = desk.canvas(&desk.reader);
    let link = &canvas["pages"][0];
    assert_eq!(
        (&link["key"], &link["version"], &link["title"]),
        (&json!(PAGE), &json!(1), &json!("Launch plan"))
    );
    assert_eq!(link["canvas_version"], json!(1));
    assert_eq!(link["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!((&link["view"], &link["stale"]), (&json!("plan"), &json!(false)));
    let page_again = desk.page(&desk.reader, link["key"].as_str().unwrap());
    assert_eq!(page_again["key"], json!(PAGE));
    assert_eq!(desk.canvas(&desk.reader)["version"], json!(1));

    // A reader opens the page with its features, and is refused when they try to create one.
    assert_eq!(page["key"], json!(PAGE));
    act(&desk.server, &desk.reader, "canvas.page", &desk.page_ask("plans/reader")).refused(403, "forbidden");
    act(
        &desk.server,
        &desk.reader,
        "canvas.page_update",
        &json!({"page": {"key": PAGE, "version": 1}, "canvas": {"key": CANVAS, "version": 1}}),
    )
    .refused(403, "forbidden");
    look(&desk.server, &desk.reader, "page?key=plans%2Freader").refused(404, "unknown_name");

    // Another page type is not a plan, and stays an ordinary page.
    let summary = act(&desk.server, &desk.ana, "canvas.page", &json!({"canvas": {"key": CANVAS, "version": 1}, "page": {"key": "summaries/launch", "title": "Launch summary", "view": "summary"}})).is(200).json();
    assert_eq!(summary["view"], json!("summary"));
    assert_eq!(summary["elements"], json!(["f1", "s1", "s2", "s3"]));
    let summary_page = desk.page(&desk.reader, "summaries/launch");
    let summary_text = summary_page["text"]["markdown"].as_str().unwrap();
    assert!(summary_text.contains("## Summary"), "{summary_text}");
    assert!(!summary_text.contains("## Goal"), "a summary does not become a plan: {summary_text}");
    assert!(!summary_text.contains("## Human check"), "a summary does not become a plan: {summary_text}");
    assert_eq!(summary_page["handoff"]["view"], json!("summary"));
}

/// Scenario: canvas-handoff: The plan page is edited as a page
/// Scenario: canvas-handoff: Another page is not a plan
#[test]
fn a_plan_page_is_edited_as_an_ordinary_page() {
    let desk = desk();
    desk.make_plan(PAGE);
    let before = desk.page(&desk.ana, PAGE);
    let text = before["text"]["markdown"].as_str().unwrap().to_owned();
    let changed = format!("{text}\nA line that a person added.\n");
    let saved = act(&desk.server, &desk.ana, "page.save", &json!({"key": PAGE, "saw": 1, "text": changed}))
        .is(200)
        .json();
    assert_eq!(saved["version"], json!(2), "the page gets a new version like any page");
    let after = desk.page(&desk.reader, PAGE);
    assert_eq!((&after["version"], &after["newest"]), (&json!(2), &json!(2)));
    assert!(after["text"]["markdown"].as_str().unwrap().contains("A line that a person added."));
    assert_eq!(after["handoff"]["view"], json!("plan"), "the plan view shows that version");
    assert_eq!(after["handoff"]["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!((&after["handoff"]["stale"], &after["handoff"]["approved"]), (&json!(false), &Value::Null));
    // The old version stays and still says what it said.
    let old = desk.artifact(&desk.ana, PAGE);
    assert_eq!(old["version"], json!(2));
    let first =
        desk.server.get_once(&desk.reader, "/api/artifact?key=plans%2Flaunch&version=1").is(200).json();
    assert_eq!(first["version"], json!(1));
    assert!(!first["text"].as_str().unwrap_or_default().contains("A line that a person added."));
    assert_eq!(first["handoff"]["view"], json!("plan"));
}

fn describe(desk: &Desk, ask: &Value) -> Value {
    act(&desk.server, &desk.ana, "canvas.page", ask).is(200).json()
}

/// Scenario: canvas-handoff: The canvas changes
/// Scenario: canvas-handoff: The page is updated
/// Scenario: canvas-handoff: A person approves the page
/// Scenario: canvas-handoff: An agent tries to approve
/// Scenario: canvas-handoff: Tasks wait for approval
/// Scenario: canvas-handoff: Tasks are ordinary and pinned
/// Scenario: canvas-handoff: A reader creates tasks
/// Scenario: canvas-handoff: A task moves
/// Scenario: canvas-handoff: A task is done
/// Scenario: canvas-handoff: A task waits for a person
/// Scenario: canvas-handoff: The page is stale and tasks exist
#[test]
fn approval_tasks_and_task_state_return_to_the_page_and_the_canvas() {
    let desk = desk();
    desk.make_plan(PAGE);

    // The canvas moves to version 2: the page is stale and still names version 1.
    desk.push_canvas(
        1,
        vec![
            frame("f1", "Launch"),
            inside("s1", "Who is it for?", "f1"),
            inside("s2", "Price is unclear?", "f1"),
            sticky("s3", "A new note"),
        ],
    )
    .is(200);
    let stale = desk.page(&desk.reader, PAGE);
    assert_eq!(stale["handoff"]["stale"], json!(true));
    assert_eq!(stale["handoff"]["canvas"], json!({"key": CANVAS, "version": 1}));
    assert_eq!(stale["handoff"]["canvas_newest"], json!(2));
    assert_eq!(stale["handoff"]["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!(stale["review"]["moved"], json!([CANVAS]));
    assert!(stale["text"]["markdown"].as_str().unwrap().contains("at version 1"));
    assert_eq!(desk.canvas(&desk.reader)["pages"][0]["stale"], json!(true));

    // A person updates the page to version 2 of the canvas.
    let updated = act(&desk.server, &desk.ana, "canvas.page_update", &json!({"page": {"key": PAGE, "version": 1}, "canvas": {"key": CANVAS, "version": 2}, "elements": ["f1", "s1", "s2", "s3"]})).is(200).json();
    assert_eq!(updated["page"]["version"], json!(2));
    assert_eq!(updated["canvas"], json!({"key": CANVAS, "version": 2}));
    assert_eq!(updated["stale"], json!(false));
    assert_eq!(updated["elements"], json!(["f1", "s1", "s2", "s3"]));
    let page = desk.page(&desk.reader, PAGE);
    assert_eq!(page["version"], json!(2));
    assert_eq!(page["handoff"]["stale"], json!(false));
    assert!(page["text"]["markdown"].as_str().unwrap().contains("at version 2"));
    let first_version =
        desk.server.get_once(&desk.reader, "/api/artifact?key=plans%2Flaunch&version=1").is(200).json();
    assert_eq!(first_version["handoff"]["canvas"], json!({"key": CANVAS, "version": 1}));

    // An agent cannot approve the page.
    let ask = json!({"page": {"key": PAGE, "version": 2}});
    act(&desk.server, &desk.writer, "canvas.page_approve", &ask).refused(403, "forbidden");
    assert_eq!(desk.page(&desk.reader, PAGE)["handoff"]["approved"], Value::Null, "the page still waits");

    // Tasks wait for approval: no task is made from an unapproved page.
    let task = |name: &str, owner: Option<&str>| {
        let mut task =
            json!({"name": name, "title": format!("Do {name}"), "goal": "Finish it from the page."});
        if let Some(owner) = owner {
            task["for"] = json!(owner);
        }
        task
    };
    let tasks = json!([
        task("draft", Some("agents/writer")),
        task("review", Some("agents/writer")),
        task("publish", Some("people/bo"))
    ]);
    act(
        &desk.server,
        &desk.bo,
        "canvas.create_tasks",
        &json!({"page": {"key": PAGE, "version": 2}, "tasks": tasks}),
    )
    .refused(400, "invalid");
    assert_eq!(
        desk.server.get_once(&desk.reader, "/v1/tasks?page=plans%2Flaunch").is(200).json()["total"],
        json!(0)
    );

    // A person who may approve approves version 2, and the approval names the person.
    let approved = act(&desk.server, &desk.ana, "canvas.page_approve", &ask).is(200).json();
    assert_eq!(approved["approved"]["version"], json!(2));
    assert_eq!(approved["approved"]["by"], json!("people/ana"));
    assert!(approved["approved"]["at"].is_string(), "{approved}");
    assert_eq!(approved["page"]["version"], json!(2));

    // A person who may work creates three ordinary tasks, pinned to the page and the canvas.
    let made = act(
        &desk.server,
        &desk.bo,
        "canvas.create_tasks",
        &json!({"page": {"key": PAGE, "version": 2}, "tasks": tasks}),
    )
    .is(200)
    .json();
    let lines = made["tasks"].as_array().unwrap();
    assert_eq!(lines.len(), 3, "three tasks show on the page: {made}");
    assert_eq!(lines[0]["is"], json!("to_do"));
    assert_eq!(lines[0]["page"], json!(PAGE));
    let keys: Vec<String> = lines.iter().map(|line| line["key"].as_str().unwrap().to_owned()).collect();
    let board = desk.server.get_once(&desk.reader, "/v1/tasks?page=plans%2Flaunch").is(200).json();
    assert_eq!(board["total"], json!(3), "they show in the ordinary task board and on the page");
    for key in &keys {
        let story = desk
            .server
            .get_once(&desk.reader, &format!("/v1/task?task={}", key.replace('/', "%2F")))
            .is(200)
            .json();
        let inputs = story["task"]["inputs"].as_array().unwrap();
        let pinned = |name: &str| {
            inputs.iter().find(|one| one["key"] == json!(name)).and_then(|one| one["version"].as_u64())
        };
        assert_eq!(pinned(PAGE), Some(2), "each task pins the page: {story}");
        assert_eq!(pinned(CANVAS), Some(2), "each task pins the canvas: {story}");
        assert_eq!(story["task"]["page"], json!(PAGE));
        assert!(story["task"]["for"].is_string(), "each task has an owner");
    }
    let page = desk.page(&desk.reader, PAGE);
    assert_eq!(page["handoff"]["tasks"].as_array().unwrap().len(), 3);
    let canvas = desk.canvas(&desk.reader);
    assert_eq!(canvas["tasks"].as_array().unwrap().len(), 3, "the canvas shows the tasks too");

    // A reader cannot create tasks.
    act(
        &desk.server,
        &desk.reader,
        "canvas.create_tasks",
        &json!({"page": {"key": PAGE, "version": 2}, "tasks": [task("nope", None)]}),
    )
    .refused(403, "forbidden");
    assert_eq!(
        desk.server.get_once(&desk.reader, "/v1/tasks?page=plans%2Flaunch").is(200).json()["total"],
        json!(3)
    );

    // A task moves: the page's task part and the canvas show the new state, and the link resolves.
    let of = |name: &str| {
        keys.iter()
            .find(|key| key.ends_with(&format!("/{name}")))
            .cloned()
            .unwrap_or_else(|| panic!("no task {name}: {keys:?}"))
    };
    let first = of("draft");
    let claimed = act(&desk.server, &desk.writer, "task.claim", &json!({"task": first})).is(200).json();
    let state_of = |key: &str| -> (Value, Value) {
        let board = desk.server.get_once(&desk.reader, "/v1/tasks?page=plans%2Flaunch").is(200).json();
        let on_page =
            board["lines"].as_array().unwrap().iter().find(|one| one["key"] == json!(key)).unwrap().clone();
        let canvas = desk.canvas(&desk.reader);
        let on_canvas =
            canvas["tasks"].as_array().unwrap().iter().find(|one| one["key"] == json!(key)).unwrap().clone();
        assert_eq!(on_canvas["is"], on_page["is"], "the canvas and the page show one state");
        assert_eq!(on_canvas["state"], on_page["state"]);
        let page = desk.page(&desk.reader, PAGE);
        let on_handoff = page["handoff"]["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"] == json!(key))
            .unwrap()
            .clone();
        assert_eq!(on_handoff["is"], on_page["is"]);
        (on_page["is"].clone(), on_page["state"].clone())
    };
    let (is, state) = state_of(&first);
    assert_eq!(is, json!("in_work"), "the page's task part and the canvas show the new state");
    assert_eq!(state["claimed"]["by"], json!("agents/writer"), "{state}");
    desk.server.get_once(&desk.reader, &format!("/v1/task?task={}", first.replace('/', "%2F"))).is(200);

    // A task is done: it shows done where the page and the canvas are shown.
    act(
        &desk.server,
        &desk.writer,
        "task.hand_in",
        &json!({"held": claimed["held"], "done": true, "note": "Finished"}),
    )
    .is(200);
    let (is, _) = state_of(&first);
    assert_eq!(is, json!("done"), "done where the page and canvas are shown");

    // A task waits for a person, and nothing is marked done.
    let second = of("review");
    let claimed = act(&desk.server, &desk.writer, "task.claim", &json!({"task": second})).is(200).json();
    act(
        &desk.server,
        &desk.writer,
        "task.ask",
        &json!({"held": claimed["held"], "question": "Which budget?"}),
    )
    .is(200);
    let (is, state) = state_of(&second);
    assert_eq!(is, json!("waits"), "the page and canvas say that it waits for a person");
    assert!(state.get("waiting").is_some(), "nothing is marked done: {state}");

    // A task card on the canvas reads the state of its task.
    let other = act(
        &desk.server,
        &desk.ana,
        "task.assign",
        &json!({"tasks": [{"name": "card", "title": "Card task", "goal": "Show its state."}]}),
    )
    .is(200)
    .json();
    let card_task = other["tasks"][0].as_str().unwrap().to_owned();
    desk.push_canvas(
        2,
        vec![
            frame("f1", "Launch"),
            inside("s1", "Who is it for?", "f1"),
            inside("s2", "Price is unclear?", "f1"),
            sticky("s3", "A new note"),
            json!({"id": "c1", "at": at(0.0, 0.0, 220.0, 120.0), "kind": {"card": {"key": card_task}}}),
        ],
    )
    .is(200);
    let canvas = desk.canvas(&desk.reader);
    assert_eq!(canvas["version"], json!(3));
    let card = canvas["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["key"] == json!(card_task))
        .expect("the canvas resolves a task card to its task");
    assert_eq!(card["is"], json!("to_do"));
    assert_eq!(card["title"], json!("Card task"));

    // The page is stale and tasks exist: the page says stale, the tasks and links remain, and a person updates it.
    let stale = desk.page(&desk.reader, PAGE);
    assert_eq!(stale["handoff"]["stale"], json!(true));
    assert_eq!(stale["handoff"]["tasks"].as_array().unwrap().len(), 3, "the tasks remain");
    for key in &keys {
        desk.server.get_once(&desk.reader, &format!("/v1/task?task={}", key.replace('/', "%2F"))).is(200);
    }
    let updated = act(&desk.server, &desk.ana, "canvas.page_update", &json!({"page": {"key": PAGE, "version": 2}, "canvas": {"key": CANVAS, "version": 3}, "elements": ["f1", "s1", "s2", "s3"]})).is(200).json();
    assert_eq!(updated["stale"], json!(false));
    assert_eq!(updated["page"]["version"], json!(3));
    assert_eq!(updated["tasks"].as_array().unwrap().len(), 3, "the tasks stay with the new page version");
    assert_eq!(desk.page(&desk.reader, PAGE)["handoff"]["stale"], json!(false));
}

/// Scenario: canvas-handoff: A passage claims a canvas element
#[test]
fn a_passage_that_names_a_canvas_element_is_not_a_place_in_the_page() {
    let desk = desk();
    desk.make_plan(PAGE);
    let page = desk.page(&desk.ana, PAGE);
    let text = page["text"]["markdown"].as_str().unwrap().to_owned();
    let artifact = json!({"_artifact": {"title": "Launch plan", "body": {"markdown": text}, "cites": [{"at": {"element": "s1"}, "key": CANVAS}]}});
    let pushed = desk.server.post(&desk.ana, "/v1/team/push", &json!({"artifacts": [{"key": PAGE, "saw": 1, "artifact": artifact}], "rests_on": {PAGE: [{"key": CANVAS, "version": 1}]}}));
    pushed.is(200);
    let reviewed = desk.artifact(&desk.ana, PAGE);
    let problems = reviewed["problems"].as_array().expect("citation problems are reported").clone();
    let said: Vec<&str> = problems.iter().map(|one| one.as_str().unwrap()).collect();
    assert!(
        said.iter()
            .any(|one| one.contains("the page has no single element for `canvases/launch` with the id `s1`")),
        "a canvas element is not a place in the page: {said:?}"
    );
    // It does not count as element-level provenance: the page still lists its elements in its source part only.
    assert_eq!(reviewed["handoff"]["elements"], json!(["f1", "s1", "s2"]));
    assert_eq!(reviewed["handoff"]["canvas"], json!({"key": CANVAS, "version": 1}));
    // A person may still comment or refuse, and the store keeps what was written.
    assert_eq!(reviewed["version"], json!(2));
}
