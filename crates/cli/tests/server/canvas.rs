//! Canvas reads and proposals over the server's own routes.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::person;
use crate::reads::look;

const CANVAS: &str = "canvases/launch";

struct Desk {
    server: Server,
    ana: String,
    worker: String,
    writer: String,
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
    let (ana, worker, writer, reader, other) = (
        key("people/ana", "manage"),
        key("people/bo", "work"),
        key("agents/writer", "work"),
        key("people/guest", "read"),
        folder.key("beta", "people/bo", "manage").1,
    );
    let server = folder.serve();
    let canvas = json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [sticky("s1", "Who is it for?")]}}}});
    server.write(&ana, CANVAS, &canvas, "supported").is(200);
    Desk { server, ana, worker, writer, reader, other, _folder: folder }
}

impl Desk {
    fn propose(&self, by: &str, saw: u64, id: &str) -> Value {
        let ask = json!({"key": CANVAS, "saw": saw, "operations": [{"op": "add", "element": sticky(id, "A new idea")}]});
        act(&self.server, by, "canvas.propose", &ask).is(200).json()
    }

    fn canvas(&self, by: &str, query: &str) -> Value {
        look(&self.server, by, &format!("canvas?key=canvases%2Flaunch{query}")).is(200).json()
    }
}

/// Scenario: canvas-proposals: An agent proposes changes
/// Scenario: canvas-proposals: A person accepts
/// Scenario: canvas-proposals: A proposal makes no version by itself
#[test]
fn a_canvas_is_read_proposed_and_accepted() {
    let desk = desk();
    let before = desk.canvas(&desk.reader, "");
    assert_eq!((&before["version"], before["elements"].as_array().unwrap().len()), (&json!(1), 1));
    assert_eq!(before["elements"][0]["id"], json!("s1"));
    assert_eq!(before["title"], json!("Launch sketch"));

    let made = desk.propose(&desk.writer, 1, "s3");
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = made["proposal"]["version"].as_u64().unwrap();
    assert_eq!((saw, &made["canvas"]), (1, &Value::Null));

    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("pending"), "{listed}");
    assert_eq!(listed["proposals"][0]["proposal"]["author"], json!("agents/writer"));
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1), "a proposal writes no canvas version");

    let accepted = act(&desk.server, &desk.ana, "canvas.accept", &json!({"proposal": proposal, "saw": saw}))
        .is(200)
        .json();
    assert_eq!(accepted["canvas"]["version"], json!(2));
    let after = desk.canvas(&desk.reader, "");
    assert_eq!((&after["version"], after["elements"].as_array().unwrap().len()), (&json!(2), 2));
    assert_eq!(after["elements"][1]["id"], json!("s3"));

    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("accepted"), "{listed}");
    assert_eq!(listed["proposals"][0]["proposal"]["decision"]["by"], json!("people/ana"));
}

/// Scenario: canvas-proposals: The canvas moved
/// Scenario: canvas-proposals: An agent tries to accept
/// Scenario: canvas-proposals: A reader tries to accept
#[test]
fn only_a_person_who_may_work_accepts_and_a_moved_canvas_is_refused() {
    let desk = desk();
    let made = desk.propose(&desk.writer, 1, "s3");
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = made["proposal"]["version"].as_u64().unwrap();
    let accept = json!({"proposal": proposal, "saw": saw});

    act(&desk.server, &desk.writer, "canvas.accept", &accept).refused(403, "forbidden");
    act(&desk.server, &desk.reader, "canvas.accept", &accept).refused(403, "forbidden");
    let by_reader = json!({"key": CANVAS, "saw": 1, "operations": [{"op": "remove", "id": "s1"}]});
    act(&desk.server, &desk.reader, "canvas.propose", &by_reader).refused(403, "forbidden");

    // The canvas moves while the proposal waits: its base is now old.
    let changed = json!({"artifacts": [{"key": CANVAS, "saw": 1, "artifact": {"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [sticky("s1", "Moved on")]}}}}}]});
    desk.server.post(&desk.ana, "/v1/team/push", &changed).is(200);
    act(&desk.server, &desk.ana, "canvas.accept", &accept).refused(409, "conflict");
    let after = desk.canvas(&desk.reader, "");
    assert_eq!((&after["version"], after["elements"].as_array().unwrap().len()), (&json!(2), 1));
    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("pending"), "{listed}");
}

/// Scenario: canvas-proposals: A person rejects
/// Scenario: canvas-proposals: Undo an accepted change
/// Scenario: canvas-proposals: A reader tries to undo
#[test]
fn a_person_rejects_and_undoes_without_erasing_history() {
    let desk = desk();
    let made = desk.propose(&desk.writer, 1, "s3");
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = made["proposal"]["version"].as_u64().unwrap();
    let rejected = act(&desk.server, &desk.ana, "canvas.reject", &json!({"proposal": proposal, "saw": saw}))
        .is(200)
        .json();
    assert_eq!(&rejected["canvas"], &Value::Null);
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1));
    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("rejected"), "{listed}");

    let again = desk.propose(&desk.writer, 1, "s4");
    let proposal = again["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = again["proposal"]["version"].as_u64().unwrap();
    let accepted = act(&desk.server, &desk.ana, "canvas.accept", &json!({"proposal": proposal, "saw": saw}))
        .is(200)
        .json();
    let saw = accepted["proposal"]["version"].as_u64().unwrap();
    let undo = act(
        &desk.server,
        &desk.ana,
        "canvas.undo",
        &json!({"proposal": proposal, "saw": saw, "canvas_saw": 2}),
    )
    .is(200)
    .json();
    assert_eq!(undo["canvas"]["version"], json!(3));
    let newest = desk.canvas(&desk.reader, "");
    assert_eq!((&newest["version"], newest["elements"].as_array().unwrap().len()), (&json!(3), 1));
    let accepted_version = desk.canvas(&desk.reader, "&version=2");
    assert_eq!(accepted_version["elements"].as_array().unwrap().len(), 2, "the accepted version stays");
    // A reader cannot undo, and nothing changes.
    act(
        &desk.server,
        &desk.reader,
        "canvas.undo",
        &json!({"proposal": proposal, "saw": saw, "canvas_saw": 3}),
    )
    .refused(403, "forbidden");
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(3));
}

#[test]
fn a_canvas_outline_is_cut_in_parts() {
    let desk = desk();
    let page = desk.canvas(&desk.reader, "&limit=1");
    assert_eq!(
        (&page["total"], &page["left"], page["elements"].as_array().unwrap().len()),
        (&json!(1), &json!(0), 1)
    );
    assert_eq!(page["elements"][0]["kind"], json!("sticky"));
    assert_eq!(page["elements"][0]["text"], json!("Who is it for?"));
    // A version that is not there is the same as a canvas that is not there.
    look(&desk.server, &desk.reader, "canvas?key=canvases%2Flaunch&version=9").refused(404, "not_found");
}

/// Scenario: canvas-agent: An agent reads the canvas
/// Scenario: canvas-agent: An agent comments
/// Scenario: canvas: An agent key reads the space
#[test]
fn a_canvas_is_read_commented_and_proposed_from_the_command_line() {
    let desk = desk();
    let writer = person(&desk.server, &desk.writer);
    let read = writer.json(&["canvas", "read", "canvases/launch"]);
    assert_eq!(read["version"], json!(1));
    assert_eq!(read["elements"][0]["id"], json!("s1"));

    let said = writer.json(&["canvas", "comment", "canvases/launch@1", "Is this right?", "--element", "s1"]);
    assert_eq!(said["key"], json!("canvases/launch"));
    let threads = look(&desk.server, &desk.reader, "page/threads?page=canvases%2Flaunch").is(200).json();
    assert_eq!(threads["threads"][0]["at"], json!({"element": "s1"}), "{threads}");

    let ops = json!([{"op": "add", "element": sticky("s3", "From the command line")}]).to_string();
    let proposed = writer.json(&["canvas", "propose", "canvases/launch@1", "--ops", &ops]);
    assert!(proposed["proposal"]["key"].as_str().unwrap().ends_with("/agents/writer/1"), "{proposed}");
    assert_eq!(proposed["canvas"], Value::Null);
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1), "a proposal writes no version");
}

/// Scenario: canvas-agent: An agent reads the canvas
/// Scenario: canvas-agent: An agent comments
/// Scenario: canvas-agent: The canvas moved before a proposal
/// Scenario: canvas-agent: A read-only key
/// Scenario: canvas-agent: A past view is written in
/// Scenario: canvas: A canvas in a past view
/// Scenario: canvas-proposals: An agent proposes changes
/// Scenario: canvas-proposals: The canvas moved
#[test]
fn agents_read_comment_and_propose_over_mcp_with_a_version_guard() {
    let desk = desk();
    let read = desk.server.tool(&desk.writer, "canvas_read", &json!({"key": CANVAS})).unwrap();
    assert_eq!(read["version"], json!(1));
    assert_eq!(read["elements"][0]["id"], json!("s1"));

    // A read-only key may read, and is offered no canvas write.
    let by_guest = desk.server.tool(&desk.reader, "canvas_read", &json!({"key": CANVAS})).unwrap();
    assert_eq!(by_guest["version"], json!(1));
    for (tool, given) in [
        ("canvas_comment", json!({"key": CANVAS, "saw": 1, "text": "No"})),
        ("canvas_propose", json!({"key": CANVAS, "saw": 1, "operations": []})),
    ] {
        let refused = desk.server.tool(&desk.reader, tool, &given).unwrap_err();
        let said = refused.get("error").unwrap_or(&refused);
        assert!(said["message"].as_str().unwrap().contains("no tool"), "{tool}: {refused}");
    }

    // A comment is an anchored thread, and the canvas stays where it is.
    let said = desk
        .server
        .tool(
            &desk.writer,
            "canvas_comment",
            &json!({"key": CANVAS, "saw": 1, "text": "Is this right?", "element": "s1"}),
        )
        .unwrap();
    assert_eq!((&said["key"], &said["version"]), (&json!(CANVAS), &json!(1)));
    let threads = look(&desk.server, &desk.reader, "page/threads?page=canvases%2Flaunch").is(200).json();
    assert_eq!(threads["threads"][0]["at"], json!({"element": "s1"}), "{threads}");
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1));

    // A proposal waits outside the canvas, and no tool decides it.
    let operations = json!([{"op": "add", "element": sticky("s3", "From MCP")}]);
    let made = desk
        .server
        .tool(&desk.writer, "canvas_propose", &json!({"key": CANVAS, "saw": 1, "operations": operations}))
        .unwrap();
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    assert!(proposal.ends_with("/agents/writer/1"), "{made}");
    assert_eq!(made["canvas"], Value::Null);
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1), "a proposal writes no version");

    // The canvas moves: a proposal on the version the agent saw names both versions and stores nothing.
    let changed = json!({"artifacts": [{"key": CANVAS, "saw": 1, "artifact": {"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [sticky("s1", "Moved on")]}}}}}]});
    desk.server.post(&desk.ana, "/v1/team/push", &changed).is(200);
    let late =
        json!({"key": CANVAS, "saw": 1, "operations": [{"op": "add", "element": sticky("s4", "Late")}]});
    let refused = desk.server.tool(&desk.writer, "canvas_propose", &late).unwrap_err();
    let said = refused.get("error").unwrap_or(&refused);
    assert_eq!(said["code"], "conflict", "{refused}");
    assert!(said["message"].as_str().unwrap().contains("`canvases/launch` is at 2, not 1"), "{said}");
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(2), "nothing was stored");

    // It reads the new version and proposes again.
    let now = desk.server.tool(&desk.writer, "canvas_read", &json!({"key": CANVAS})).unwrap();
    assert_eq!(now["version"], json!(2));
    let again = desk
        .server
        .tool(
            &desk.writer,
            "canvas_propose",
            &json!({"key": CANVAS, "saw": 2, "operations": [{"op": "remove", "id": "s1"}]}),
        )
        .unwrap();
    assert!(again["proposal"]["key"].as_str().unwrap().ends_with("/agents/writer/2"), "{again}");

    // A past view cannot be written in, from the command line.
    let writer = person(&desk.server, &desk.writer);
    let past = writer
        .refused_in(&writer.work, &["--as-of", "2020-01-01", "canvas", "comment", "canvases/launch@2", "No"]);
    assert_eq!(past["code"], "past_view", "{past}");
}

/// Another space cannot read a canvas, its threads, proposals or activity, or act on it.
/// Scenario: canvas-threads: A closed canvas is asked for
/// Scenario: canvas-proposals: A pending proposal is read
/// Scenario: canvas: A canvas is closed to a reader
/// Scenario: canvas: Another space asks
#[test]
fn a_canvas_is_closed_to_another_space() {
    let desk = desk();
    let said = desk
        .server
        .tool(
            &desk.writer,
            "canvas_comment",
            &json!({"key": CANVAS, "saw": 1, "text": "Who is it for?", "element": "s1"}),
        )
        .unwrap();
    let thread = said["thread"].as_str().unwrap().to_owned();
    let made = desk.propose(&desk.writer, 1, "s3");
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = made["proposal"]["version"].as_u64().unwrap();
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1));

    // Reads in the other space answer as for a canvas that is not there, and say nothing of it.
    for what in [
        "canvas?key=canvases%2Flaunch",
        "canvas/proposals?canvas=canvases%2Flaunch",
        "canvas/activity?canvas=canvases%2Flaunch",
        "page/threads?page=canvases%2Flaunch",
    ] {
        let answer = look(&desk.server, &desk.other, what);
        answer.refused(404, "not_found");
        let text = answer.text();
        assert!(!text.contains("Launch sketch"), "{what}: {text}");
        assert!(!text.contains("Who is it for"), "{what}: {text}");
    }
    // The agent tools in the other space do not find it either.
    for (tool, given) in [
        ("canvas_read", json!({"key": CANVAS})),
        ("canvas_comment", json!({"key": CANVAS, "saw": 1, "text": "No"})),
        ("canvas_propose", json!({"key": CANVAS, "saw": 1, "operations": []})),
    ] {
        let refused = desk.server.tool(&desk.other, tool, &given).unwrap_err();
        let said = refused.get("error").unwrap_or(&refused);
        assert_eq!(said["code"], json!("not_found"), "{tool}: {refused}");
        assert!(!refused.to_string().contains("Launch sketch"), "{tool}: {refused}");
    }
    // The actions refuse as if the canvas were not there, and store nothing.
    for (action, ask) in [
        ("canvas.propose", json!({"key": CANVAS, "saw": 1, "operations": []})),
        (
            "canvas.give",
            json!({"canvas": {"key": CANVAS, "version": 1}, "elements": [], "task": {"name": "steal", "title": "Take it", "goal": "Read it."}}),
        ),
        ("canvas.accept", json!({"proposal": proposal, "saw": saw})),
        ("canvas.reject", json!({"proposal": proposal, "saw": saw})),
        ("canvas.undo", json!({"proposal": proposal, "saw": saw, "canvas_saw": 1})),
        ("thread.reply", json!({"thread": thread, "text": "No"})),
        ("thread.resolve", json!({"thread": thread})),
        ("thread.open_again", json!({"thread": thread})),
    ] {
        act(&desk.server, &desk.other, action, &ask).refused(404, "not_found");
    }
    // The command line in the other space answers as it does for a canvas that is not there.
    let other = person(&desk.server, &desk.other);
    for (args, missing) in [
        (vec!["canvas", "read", "canvases/launch"], vec!["canvas", "read", "canvases/nothing"]),
        (
            vec!["canvas", "comment", "canvases/launch@1", "No"],
            vec!["canvas", "comment", "canvases/nothing@1", "No"],
        ),
        (
            vec!["canvas", "propose", "canvases/launch@1", "--ops", "[]"],
            vec!["canvas", "propose", "canvases/nothing@1", "--ops", "[]"],
        ),
    ] {
        let refused = other.refused_in(&other.work, &args);
        let absent = other.refused_in(&other.work, &missing);
        assert_eq!(refused["code"], absent["code"], "{args:?}: {refused} / {absent}");
        assert!(!refused.to_string().contains("Launch sketch"), "{args:?}: {refused}");
        assert!(!refused.to_string().contains("Who is it for"), "{args:?}: {refused}");
    }
    // Nothing in the space changed.
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1), "nothing was written");
    let threads = look(&desk.server, &desk.reader, "page/threads?page=canvases%2Flaunch").is(200).json();
    assert_eq!(threads["open"], json!(1), "one thread, and no reply: {threads}");
    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"].as_array().unwrap().len(), 1, "{listed}");
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("pending"), "{listed}");
}

/// A read-only key is refused every canvas write, an agent does not decide or write a canvas directly, and a
/// person who may work accepts.
/// Scenario: canvas-agent: A read-only key
/// Scenario: canvas-proposals: A reader tries to accept
/// Scenario: canvas-proposals: A reader tries to undo
/// Scenario: canvas-proposals: An agent tries to accept
/// Scenario: canvas-proposals: An agent writes the canvas directly
/// Scenario: canvas: A reader tries to change it
#[test]
fn roles_and_direct_canvas_writes_are_refused() {
    let desk = desk();
    let made = desk.propose(&desk.writer, 1, "s3");
    let proposal = made["proposal"]["key"].as_str().unwrap().to_owned();
    let saw = made["proposal"]["version"].as_u64().unwrap();
    let accept = json!({"proposal": proposal, "saw": saw});
    let undo = json!({"proposal": proposal, "saw": saw, "canvas_saw": 1});
    let give = json!({"canvas": {"key": CANVAS, "version": 1}, "elements": ["s1"], "task": {"name": "give", "title": "Draw", "goal": "Write it."}});
    let propose =
        json!({"key": CANVAS, "saw": 1, "operations": [{"op": "add", "element": sticky("s4", "No")}]});

    // A reader may read, and is refused every write.
    let read = look(&desk.server, &desk.reader, "canvas?key=canvases%2Flaunch").is(200).json();
    assert_eq!(read["version"], json!(1));
    for (action, ask) in [
        ("canvas.propose", &propose),
        ("canvas.accept", &accept),
        ("canvas.reject", &accept),
        ("canvas.undo", &undo),
        ("canvas.give", &give),
    ] {
        act(&desk.server, &desk.reader, action, ask).refused(403, "forbidden");
    }
    // An agent with the role to work does not accept, reject, undo or give work.
    for (action, ask) in [
        ("canvas.accept", &accept),
        ("canvas.reject", &accept),
        ("canvas.undo", &undo),
        ("canvas.give", &give),
    ] {
        act(&desk.server, &desk.writer, action, ask).refused(403, "forbidden");
    }
    // It does not push or write a canvas directly either: the change waits as a proposal.
    let changed = json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [sticky("s1", "By the agent")]}}}});
    let push = json!({"artifacts": [{"key": CANVAS, "saw": 1, "artifact": changed}]});
    let answer = desk.server.post(&desk.writer, "/v1/team/push", &push);
    answer.refused(400, "invalid");
    assert!(answer.json()["message"].as_str().unwrap().contains("propose the change"), "{}", answer.text());
    let commit = json!({
        "writes": [{"key": CANVAS, "fact": {"value": changed, "kind": "derived", "status": "proposed"}}],
        "expected": [{"key": CANVAS, "version": 1}]
    });
    let answer = desk.server.post(&desk.writer, "/v1/store/commit", &commit);
    answer.refused(403, "forbidden");
    assert!(answer.json()["message"].as_str().unwrap().contains("propose the change"), "{}", answer.text());
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(1), "the direct writes changed nothing");
    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("pending"), "{listed}");
    assert_eq!(listed["proposals"].as_array().unwrap().len(), 1, "no proposal was written by hand: {listed}");

    // The command line refuses a reader's canvas writes too.
    let guest = person(&desk.server, &desk.reader);
    for args in [
        vec!["canvas", "comment", "canvases/launch@1", "No"],
        vec!["canvas", "propose", "canvases/launch@1", "--ops", "[]"],
    ] {
        let refused = guest.refused_in(&guest.work, &args);
        assert_eq!(refused["code"], json!("forbidden"), "{args:?}: {refused}");
    }

    // A person who may work accepts the waiting proposal: one new canvas version, naming them.
    let accepted = act(&desk.server, &desk.worker, "canvas.accept", &accept).is(200).json();
    assert_eq!(accepted["canvas"]["version"], json!(2));
    let after = desk.canvas(&desk.reader, "");
    assert_eq!((&after["version"], after["elements"].as_array().unwrap().len()), (&json!(2), 2));
    let listed = look(&desk.server, &desk.reader, "canvas/proposals?canvas=canvases%2Flaunch").is(200).json();
    assert_eq!(listed["proposals"][0]["proposal"]["status"], json!("accepted"), "{listed}");
    assert_eq!(listed["proposals"][0]["proposal"]["decision"]["by"], json!("people/bo"), "{listed}");

    // Neither a reader nor an agent undoes it.
    let undo = json!({"proposal": proposal, "saw": listed["proposals"][0]["version"], "canvas_saw": 2});
    act(&desk.server, &desk.reader, "canvas.undo", &undo).refused(403, "forbidden");
    act(&desk.server, &desk.writer, "canvas.undo", &undo).refused(403, "forbidden");
    assert_eq!(desk.canvas(&desk.reader, "")["version"], json!(2));
}

/// A canvas has no chat or message route, and no tool that decides a proposal.
/// Scenario: canvas-agent: A person wants an agent to answer
/// Scenario: canvas-agent: A person opens the canvas
#[test]
fn a_canvas_has_no_chat_route_or_tool() {
    let desk = desk();
    for path in ["/v1/canvas/messages", "/v1/canvas/chat", "/v1/canvas/channels"] {
        desk.server.with(&desk.ana, "GET", path, b"").refused(404, "not_found");
    }
    for action in ["canvas.message", "canvas.chat", "canvas.channels"] {
        let path = format!("/v1/do/{action}");
        let answer = desk.server.with(&desk.ana, "POST", &path, b"{}");
        answer.refused(404, "unknown_name");
        assert!(
            answer.json()["message"].as_str().unwrap().contains("there is no action"),
            "{}",
            answer.text()
        );
    }
    // The described interface has no canvas chat, message or public route.
    let spec = desk.server.ask("GET", "/v1/openapi.json", &[], b"").is(200).json();
    for path in spec["paths"].as_object().unwrap().keys() {
        let lower = path.to_lowercase();
        assert!(
            !(lower.contains("canvas")
                && (lower.contains("message") || lower.contains("chat") || lower.contains("conversation"))),
            "{path}"
        );
        assert!(
            !(lower.contains("canvas")
                && (lower.contains("public") || lower.contains("share") || lower.contains("guest"))),
            "{path}"
        );
    }
    // An agent with the role to work is offered read, comment and propose only, and no decision or chat tool.
    let listed = desk.server.rpc(&desk.writer, "tools/list", &json!({})).is(200).json();
    let tools: Vec<String> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect();
    let mut canvas: Vec<String> = tools.iter().filter(|name| name.starts_with("canvas")).cloned().collect();
    canvas.sort();
    assert_eq!(canvas, ["canvas_comment", "canvas_propose", "canvas_read"], "{tools:?}");
    for bad in ["chat", "message", "conversation", "canvas_accept", "canvas_reject", "canvas_undo"] {
        assert!(!tools.iter().any(|name| name == bad), "the tool '{bad}' is offered: {tools:?}");
    }
    // The Activity drawer is an inspector: no message list, and nothing was stored as a message.
    let all = look(&desk.server, &desk.reader, "canvas/activity?canvas=canvases%2Flaunch").is(200).json();
    assert!(all.get("messages").is_none(), "{all}");
    assert!(all["entries"].as_array().unwrap().iter().all(|one| one["kind"] != "message"), "{all}");
}

/// A canvas needs a key: no public link or guest access reads or writes it.
/// Scenario: web-canvas: No public link
#[test]
fn a_canvas_has_no_public_link_or_guest_access() {
    let desk = desk();
    for (method, path, body) in [
        ("GET", "/v1/canvas?key=canvases%2Flaunch", &b""[..]),
        ("GET", "/v1/canvas/proposals?canvas=canvases%2Flaunch", &b""[..]),
        ("GET", "/v1/canvas/activity?canvas=canvases%2Flaunch", &b""[..]),
        ("POST", "/v1/do/canvas.propose", &b"{}"[..]),
        ("POST", "/v1/do/canvas.accept", &b"{}"[..]),
        ("POST", "/v1/do/canvas.reject", &b"{}"[..]),
        ("POST", "/v1/do/canvas.undo", &b"{}"[..]),
        ("POST", "/v1/do/canvas.give", &b"{}"[..]),
        ("GET", "/api/page?key=canvases%2Flaunch", &b""[..]),
    ] {
        let headers: &[(&str, &str)] =
            if method == "POST" { &[("Content-Type", "application/json")] } else { &[] };
        desk.server.ask(method, path, headers, body).refused(401, "no_key");
    }
    // An answer carries no public link, token or guest access; the canvas is only an artifact.
    let shown = desk.canvas(&desk.reader, "");
    for field in ["link", "public", "guest", "share", "token"] {
        assert!(shown.get(field).is_none(), "{field}: {shown}");
    }
    // A key of a space that is not this one cannot read it either; there is no anonymous copy.
    let other = desk.server.tool(&desk.other, "canvas_read", &json!({"key": CANVAS})).unwrap_err();
    let said = other.get("error").unwrap_or(&other);
    assert_eq!(said["code"], json!("not_found"), "{other}");
}

/// The owner asked for the page properties of a canvas: its page read gives them, an ordinary page.set writes them,
/// and the canvas keeps its elements. The fields stay in the canvas body, so a board save keeps them as well.
#[test]
fn a_canvas_page_holds_page_properties() {
    let desk = desk();
    let page = desk.server.with(&desk.reader, "GET", "/api/page?key=canvases%2Flaunch", b"").is(200).json();
    assert_eq!((&page["key"], &page["version"]), (&json!(CANVAS), &json!(1)));
    assert_eq!(page["properties"]["list"], json!([]));
    assert_eq!(page["doc"], Value::Null, "a canvas has no page of text");

    let set = act(
        &desk.server,
        &desk.ana,
        "page.set",
        &json!({"key": CANVAS, "in": "canvases", "name": "Status", "was": null, "now": "Pilot"}),
    )
    .is(200)
    .json();
    assert_eq!(set["version"], json!(2));
    let page = desk.server.with(&desk.reader, "GET", "/api/page?key=canvases%2Flaunch", b"").is(200).json();
    let row = page["properties"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "Status")
        .unwrap()
        .clone();
    assert_eq!(row["held"], json!("Pilot"));
    assert_eq!(page["doc"], Value::Null);
    let canvas = desk.canvas(&desk.reader, "");
    assert_eq!((&canvas["version"], canvas["elements"].as_array().unwrap().len()), (&json!(2), 1));

    // A board save carries the front matter back, and the next page read still sees the property.
    let saved = json!({"artifacts": [{"key": CANVAS, "saw": 2, "artifact": {"_artifact": {
        "title": "Launch sketch",
        "body": {"canvas": {
            "format": 1,
            "elements": [sticky("s1", "Who is it for?"), sticky("s2", "A second note")],
            "properties": "---\nStatus: Pilot\n---\n",
        }},
    }}}]});
    desk.server.post(&desk.ana, "/v1/team/push", &saved).is(200);
    let page = desk.server.with(&desk.reader, "GET", "/api/page?key=canvases%2Flaunch", b"").is(200).json();
    let row = page["properties"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "Status")
        .unwrap()
        .clone();
    assert_eq!(row["held"], json!("Pilot"));
    let canvas = desk.canvas(&desk.reader, "");
    assert_eq!((&canvas["version"], canvas["elements"].as_array().unwrap().len()), (&json!(3), 2));

    // A reader sees the property and cannot change it; an empty value takes it off the page alone.
    act(
        &desk.server,
        &desk.reader,
        "page.set",
        &json!({"key": CANVAS, "in": "canvases", "name": "Status", "was": "Pilot", "now": "No"}),
    )
    .refused(403, "forbidden");
    act(
        &desk.server,
        &desk.ana,
        "page.set",
        &json!({"key": CANVAS, "in": "canvases", "name": "Status", "was": "Pilot", "now": null}),
    )
    .is(200);
    let canvas = desk.canvas(&desk.reader, "");
    assert_eq!(canvas["version"], json!(4));
    assert_eq!(canvas["elements"].as_array().unwrap().len(), 2);
}

/// A canvas stored in a newer format is refused with its reason, is not shown as another kind of page, and its
/// stored version stays as it was. A reader that cannot read it also refuses to save over it.
/// Scenario: canvas: An older reader opens it
/// Scenario: canvas: An unsupported reader is asked to change it
#[test]
fn a_future_canvas_is_unreadable_and_stays_as_it_is() {
    let folder = Folder::new();
    let key = |name: &str, role: &str| folder.key("acme", name, role).1;
    let ana = key("people/ana", "manage");
    let reader = key("people/guest", "read");
    // A server that knows a newer canvas format stored this version. The current server refuses to write a canvas it
    // cannot read, so the fixture is written straight into the store, as a newer server would have left it.
    let fact = json!({
        "value": {"_artifact": {"title": "Future", "body": {"canvas": {"format": 2, "elements": []}}}},
        "kind": "derived",
        "status": "supported"
    })
    .to_string();
    let db = folder.path.join("workspaces/acme/facts.db");
    let connection = rusqlite::Connection::open(&db).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    connection
        .execute(
            "insert into commits (id, recorded_at, author) values (1, ?1, ?2)",
            rusqlite::params![now, r#"{"session":"default","person":"people/ana"}"#],
        )
        .unwrap();
    connection
        .execute(
            "insert into versions (key, version, commit_id, fact, made) values ('canvases/future', 1, 1, ?1, null)",
            rusqlite::params![fact],
        )
        .unwrap();
    drop(connection);
    let server = folder.serve();

    // Reading the canvas is refused with the reason.
    let answer = look(&server, &reader, "canvas?key=canvases%2Ffuture");
    answer.refused(400, "invalid");
    let said = answer.json();
    let message = said["message"].as_str().unwrap();
    assert!(message.contains("`canvases/future` cannot be read"), "{said}");
    assert!(message.contains("only canvas format 1 is read, not 2"), "{said}");
    // The page view says that it is unreadable, and the app does not show it as another kind of page.
    let artifact = server.with(&reader, "GET", "/api/artifact?key=canvases%2Ffuture", b"").is(200).json();
    assert_eq!(artifact["kind"], json!("unreadable"), "{artifact}");
    assert!(
        artifact["unreadable"].as_str().unwrap().contains("only canvas format 1 is read, not 2"),
        "{artifact}"
    );
    assert!(artifact["text"].as_str().unwrap().is_empty(), "{artifact}");
    let page = server.with(&reader, "GET", "/api/page?key=canvases%2Ffuture", b"");
    page.refused(400, "invalid");
    assert!(page.json()["message"].as_str().unwrap().contains("cannot be read"), "{}", page.text());

    // A reader that cannot read this canvas does not save over it, even with a format that it knows.
    let change = json!({"artifacts": [{"key": "canvases/future", "saw": 1, "artifact": {"_artifact": {"title": "Changed", "body": {"canvas": {"format": 1, "elements": []}}}}}]});
    let refused = server.post(&ana, "/v1/team/push", &change);
    refused.refused(400, "invalid");
    let said = refused.json();
    let message = said["message"].as_str().unwrap();
    assert!(message.contains("cannot read"), "{said}");
    assert!(message.contains("only canvas format 1 is read, not 2"), "{said}");

    // The stored version is unchanged, and is still the future format.
    let connection = rusqlite::Connection::open(&db).unwrap();
    let (count, stored): (i64, String) = connection
        .query_row("select count(*), max(fact) from versions where key = 'canvases/future'", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(count, 1, "the future canvas keeps its one version, and no write was added");
    assert!(stored.contains(r#""format":2"#), "the stored format is unchanged: {stored}");
    assert!(stored.contains("Future"), "{stored}");
}
