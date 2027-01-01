//! The Activity drawer of a canvas over a real server: work, proposals, tasks and comments, without messages.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::person;
use crate::reads::look;
use crate::team::keep;

const CANVAS: &str = "canvases/launch";
const BUILDER: &str = "agents/builder";

struct Desk {
    server: Server,
    ana: String,
    writer: String,
    builder: String,
    reader: String,
    other: String,
    _folder: Folder,
}

fn sticky(id: &str, text: &str) -> Value {
    json!({"id": id, "at": {"x": 0.0, "y": 0.0, "width": 220.0, "height": 120.0}, "kind": {"sticky": {"text": text}}})
}

fn desk() -> Desk {
    let folder = Folder::new();
    let key = |name: &str, role: &str| folder.key("acme", name, role).1;
    let (ana, writer, builder, reader, other) = (
        key("people/ana", "manage"),
        key("agents/writer", "work"),
        key("agents/builder", "work"),
        key("people/guest", "read"),
        folder.key("beta", "people/bo", "manage").1,
    );
    let server = folder.serve();
    let canvas = json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [sticky("s1", "Who is it for?")]}}}});
    server.write(&ana, CANVAS, &canvas, "supported").is(200);
    // The approved handbook of the builder says that a harness runs it.
    let files = json!({
        "AGENTS.md": keep(&server, &ana, "# Role\n\nReads canvases.\n"),
        "agent.toml": keep(&server, &ana, "runs = \"plugins/dsh\"\n"),
    });
    let handbook = json!({"artifacts": [{"key": BUILDER, "artifact": {"_artifact": {"title": "Builder", "body": {"folder": files}}}}]});
    server.post(&ana, "/v1/team/push", &handbook).is(200);
    server.post(&ana, "/v1/team/review", &json!({"key": BUILDER, "saw": 1, "act": "approve"})).is(200);
    Desk { server, ana, writer, builder, reader, other, _folder: folder }
}

/// Scenario: canvas-agent: Stop is not confirmed
/// Scenario: canvas-agent: The canvas cannot see the agent
/// Scenario: canvas-agent: An external agent comments
#[test]
fn the_activity_drawer_shows_work_proposals_and_tasks_without_messages() {
    let desk = desk();
    // An external agent comments on an element and proposes a change.
    let comment = desk
        .server
        .tool(
            &desk.writer,
            "canvas_comment",
            &json!({"key": CANVAS, "saw": 1, "text": "Who is it for?", "element": "s1"}),
        )
        .unwrap();
    assert_eq!(comment["key"], json!(CANVAS));
    let acted = act(
        &desk.server,
        &desk.writer,
        "canvas.propose",
        &json!({"key": CANVAS, "saw": 1, "operations": [{"op": "add", "element": sticky("s2", "A new idea")}]}),
    );
    let made = acted.is(200).json();
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    desk.server
        .tool(
            &desk.builder,
            "canvas_comment",
            &json!({"key": CANVAS, "saw": 1, "text": "I can take this", "element": "s1"}),
        )
        .unwrap();
    // An open task that names the canvas in its inputs.
    let assigned = act(
        &desk.server,
        &desk.ana,
        "task.assign",
        &json!({"tasks": [{"name": "sketch", "title": "Draw the plan", "goal": "Write the plan.", "inputs": [{"key": CANVAS}]}]}),
    );
    let task = assigned.is(200).json()["tasks"][0].as_str().unwrap().to_owned();
    // The runner of the harness agent tells what it does.
    let told = desk.server
        .post(&desk.builder, "/v1/do/work.tell", &json!({"runs": true, "at": task, "steps": [{"id": "1", "what": "reading the canvas", "is": "runs"}]}));
    if told.status != 200 {
        panic!("{}", String::from_utf8_lossy(&told.body));
    }

    let all = look(&desk.server, &desk.reader, "canvas/activity?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(
        (&all["canvas"], &all["version"], &all["title"]),
        (&json!(CANVAS), &json!(1), &json!("Launch sketch"))
    );
    assert!(all.get("messages").is_none(), "the drawer has no message list: {all}");
    assert_eq!(all["proposals"].as_array().unwrap().len(), 1, "{all}");
    assert_eq!(all["proposals"][0]["key"], json!(proposal));
    assert_eq!(all["proposals"][0]["proposal"]["status"], json!("pending"));
    assert_eq!(all["tasks"][0]["key"], json!(task));
    assert_eq!(all["tasks"][0]["title"], json!("Draw the plan"));

    // Recent entries from comments, tasks and proposals, never messages.
    let entries = all["entries"].as_array().unwrap();
    let kinds: Vec<&str> = entries.iter().map(|one| one["kind"].as_str().unwrap()).collect();
    assert!(
        kinds.contains(&"comment") && kinds.contains(&"task") && kinds.contains(&"proposal"),
        "{entries:?}"
    );
    assert!(!kinds.contains(&"message"), "{entries:?}");
    let anchored = entries
        .iter()
        .find(|one| one["kind"] == "comment" && one["by"] == json!("agents/writer"))
        .unwrap_or_else(|| panic!("{entries:?}"));
    assert_eq!((&anchored["element"], &anchored["text"]), (&json!("s1"), &json!("Who is it for?")));
    assert!(anchored["thread"].is_string(), "{anchored}");

    // The harness agent has live work and Stop; the external agent says that Factkeep does not run it.
    let agent = |name: &str| {
        all["agents"].as_array().unwrap().iter().find(|one| one["agent"] == json!(name)).unwrap().clone()
    };
    let builder = agent(BUILDER);
    assert_eq!(builder["harness"], json!(true), "{builder}");
    assert_eq!(builder["work"]["runs"], json!(true), "{builder}");
    assert_eq!(builder["work"]["steps"][0]["what"], json!("reading the canvas"));
    let writer = agent("agents/writer");
    assert_eq!(writer["harness"], json!(false), "{writer}");
    assert!(writer.get("work").is_none(), "an external agent has no live work: {writer}");

    // A reader cannot stop it. A person who may work can, and the drawer does not say it stopped before the runner confirms.
    let stop = json!({"agent": BUILDER, "says": {"stop": {}}});
    desk.server.post(&desk.reader, "/v1/do/message.write", &stop).refused(403, "forbidden");
    desk.server.post(&desk.ana, "/v1/do/message.write", &stop).is(200);
    let stopped = look(&desk.server, &desk.reader, "canvas/activity?canvas=canvases%2Flaunch").is(200).json();
    let builder = stopped["agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["agent"] == json!(BUILDER))
        .unwrap()
        .clone();
    assert_eq!(builder["halted"]["arrived"], json!(false), "not confirmed yet: {builder}");
}

/// Scenario: canvas-agent: A reader hands over work
#[test]
fn a_person_gives_work_from_the_canvas_over_the_server() {
    let desk = desk();
    let ask = json!({
        "canvas": {"key": CANVAS, "version": 1},
        "elements": ["s1"],
        "task": {"name": "sketch", "title": "Draw the plan", "goal": "Write the plan."}
    });
    let given = act(&desk.server, &desk.ana, "canvas.give", &ask).is(200).json();
    assert_eq!(given["task"]["title"], json!("Draw the plan"));
    assert_eq!(given["snapshot"]["key"], json!("canvases/launch/snapshots/sketch"));
    assert_eq!(given["facts"], json!([]));
    // A reader cannot give work, and the task is an ordinary open task on the canvas.
    act(&desk.server, &desk.reader, "canvas.give", &ask).refused(403, "forbidden");
    let all = look(&desk.server, &desk.reader, "canvas/activity?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(all["tasks"][0]["key"], given["task"]["key"]);
}

fn card(id: &str, key: &str) -> Value {
    json!({"id": id, "at": {"x": 240.0, "y": 140.0, "width": 220.0, "height": 120.0}, "kind": {"card": {"key": key}}})
}

/// A message on the agent's own page stays there: it is not a canvas thread, chat entry or message list.
/// Scenario: canvas-agent: A message on the agent's own page
#[test]
fn a_message_on_the_agents_own_page_is_not_a_canvas_thread() {
    let desk = desk();
    let ask = json!({"agent": BUILDER, "says": {"words": {"text": "Look at the canvas", "now": false}}});
    desk.server.post(&desk.ana, "/v1/do/message.write", &ask).is(200);
    // The words stand in the talk with the agent, where its own page reads them.
    let talk = look(&desk.server, &desk.ana, "messages?agent=agents%2Fbuilder").is(200).json();
    assert!(
        talk["messages"].as_array().unwrap().iter().any(|one| one.to_string().contains("Look at the canvas")),
        "the message is in the talk with the agent: {talk}"
    );
    // It opens no thread on the canvas, and no entry or message list stands in the Activity drawer.
    let threads = look(&desk.server, &desk.ana, "page/threads?page=canvases%2Flaunch").is(200).json();
    assert_eq!(threads["open"], json!(0), "the message is not a canvas thread: {threads}");
    assert!(!threads.to_string().contains("Look at the canvas"), "{threads}");
    let all = look(&desk.server, &desk.ana, "canvas/activity?canvas=canvases%2Flaunch").is(200).json();
    assert!(all.get("messages").is_none(), "the drawer has no message list: {all}");
    assert!(all["entries"].as_array().unwrap().iter().all(|one| one["kind"] != "message"), "{all}");
    assert!(!all.to_string().contains("Look at the canvas"), "{all}");
}

/// The snapshot that a task pins, as its file bytes.
fn snapshot(server: &Server, key: &str, given: &Value) -> Value {
    let someone = person(server, key);
    let at = format!("{}@{}", given["key"].as_str().unwrap(), given["version"].as_u64().unwrap());
    someone.json(&["artifact", "get", &at, "--into", "snapshot.json"]);
    let bytes = std::fs::read(someone.work.join("snapshot.json")).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

/// A selection is context, not a wall: the agent reads beyond it. A snapshot excludes a fact closed to the requester,
/// is readable by members of the space and not by another space, and the task pins only what was readable.
/// Scenario: canvas-agent: The agent reads beyond the selection
/// Scenario: canvas-agent: A snapshot is shared
/// Scenario: canvas-agent: A fact is closed to the requester
/// Scenario: canvas: An agent key reads the space
#[test]
fn a_selection_is_not_a_wall_and_the_snapshot_leaves_out_a_closed_fact() {
    let desk = desk();
    // One fact that acme may read, and one that only beta may read.
    desk.server.write(&desk.ana, "shop/may", &json!(441), "supported").is(200);
    desk.server.write(&desk.other, "secret/offer", &json!("Hidden offer"), "supported").is(200);
    // The canvas names both in cards, and has an element outside the selection.
    let canvas = json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [
        sticky("s1", "Who is it for?"),
        sticky("s2", "Elsewhere"),
        card("c1", "shop/may"),
        card("c2", "secret/offer")
    ]}}}});
    let pushed = desk.server.post(
        &desk.ana,
        "/v1/team/push",
        &json!({"artifacts": [{"key": CANVAS, "saw": 1, "artifact": canvas}]}),
    );
    pushed.is(200);
    assert_eq!(
        desk.server
            .post(&desk.ana, "/v1/store/get", &json!({"keys": [CANVAS], "at": "latest"}))
            .is(200)
            .json()["records"][0]["version"],
        json!(2)
    );

    let give = |name: &str, elements: Value| {
        let ask = json!({
            "canvas": {"key": CANVAS, "version": 2},
            "elements": elements,
            "task": {"name": name, "title": format!("Plan {name}"), "goal": "Write the plan."}
        });
        act(&desk.server, &desk.ana, "canvas.give", &ask)
    };

    // A selection of one element: only it is in the snapshot, and the snapshot says that it is not a wall.
    let given = give("selection", json!(["s1"])).is(200).json();
    assert_eq!(given["snapshot"]["key"], json!("canvases/launch/snapshots/selection"));
    assert_eq!(given["facts"], json!([]));
    let selected = snapshot(&desk.server, &desk.ana, &given["snapshot"]);
    assert_eq!(selected["selected"], json!(["s1"]), "{selected}");
    assert_eq!(selected["elements"].as_array().unwrap().len(), 1, "{selected}");
    assert_eq!(selected["linked"], json!([]), "{selected}");
    let note = selected["note"].as_str().unwrap();
    assert!(note.contains("not a wall"), "{selected}");
    assert!(note.contains("readable by members of the space"), "{selected}");

    // The agent that holds the task may read beyond the selection: the whole canvas and another fact in the space.
    let task_key = given["task"]["key"].clone();
    let held = desk.server.tool(&desk.writer, "claim", &json!({"task": task_key})).unwrap()["held"].clone();
    assert!(held.is_object(), "{held}");
    let whole = desk.server.tool(&desk.writer, "canvas_read", &json!({"key": CANVAS})).unwrap();
    let ids: Vec<&str> =
        whole["elements"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert!(
        ids.contains(&"s2") && ids.contains(&"c1") && ids.contains(&"c2"),
        "the selection is not a wall: {whole}"
    );
    let seen = desk.server.tool(&desk.writer, "get", &json!({"keys": ["shop/may"]}));
    assert!(seen.is_ok(), "a fact outside the selection is still readable in the space: {seen:?}");

    // A member of the space may read the snapshot; a key of another space cannot.
    let member = snapshot(&desk.server, &desk.reader, &given["snapshot"]);
    assert_eq!(member["selected"], json!(["s1"]));
    let beta = person(&desk.server, &desk.other);
    let at = format!(
        "{}@{}",
        given["snapshot"]["key"].as_str().unwrap(),
        given["snapshot"]["version"].as_u64().unwrap()
    );
    let refused = beta.refused_in(&beta.work, &["artifact", "get", &at]);
    assert_eq!(refused["code"], json!("not_found"), "{refused}");
    assert!(!refused.to_string().contains("Who is it for"), "{refused}");

    // The whole canvas hands over what the requester may read, and leaves the closed fact out, key and version and all.
    let whole_given = give("whole", json!([])).is(200).json();
    assert_eq!(whole_given["facts"], json!([{"key": "shop/may", "version": 1}]));
    let all = snapshot(&desk.server, &desk.ana, &whole_given["snapshot"]);
    assert_eq!(all["selected"], json!(["s1", "s2", "c1", "c2"]), "{all}");
    assert_eq!(all["linked"], json!([{"key": "shop/may", "version": 1}]), "{all}");
    let closed = all["elements"].as_array().unwrap().iter().find(|one| one["id"] == "c2").unwrap();
    assert_eq!(
        closed["kind"],
        json!({"card": {"readable": false}}),
        "the closed fact leaves its key out: {closed}"
    );
    assert!(!all.to_string().contains("secret/offer"), "{all}");
    assert!(!all.to_string().contains("Hidden offer"), "{all}");
    assert!(!whole_given.to_string().contains("secret/offer"), "{whole_given}");

    // The task pins the canvas, the snapshot and the readable fact, and not the closed one.
    let raw = desk
        .server
        .post(&desk.ana, "/v1/store/get", &json!({"keys": [whole_given["task"]["key"]], "at": "latest"}))
        .is(200)
        .json();
    let task = &raw["records"][0]["fact"]["value"]["_task"];
    let inputs = task["inputs"].as_array().unwrap();
    let pin = |key: &str| {
        inputs.iter().find(|one| one["key"] == json!(key)).and_then(|one| one["version"].as_u64())
    };
    assert_eq!(pin(CANVAS), Some(2), "{task}");
    assert_eq!(pin("canvases/launch/snapshots/whole"), Some(1), "{task}");
    assert_eq!(pin("shop/may"), Some(1), "{task}");
    assert_eq!(pin("secret/offer"), None, "the task leaves the closed fact out: {task}");

    // The other space cannot read the fact either.
    let refused = desk.server.tool(&desk.other, "get", &json!({"keys": ["shop/may"]})).unwrap_err();
    let said = refused.get("error").unwrap_or(&refused);
    assert_eq!(said["code"], json!("not_found"), "{refused}");
}
