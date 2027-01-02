//! One click: what an agent's page reads, the fixed requests for the desktop app, and the prompt.

use serde_json::{Value, json};

use super::client::{Answer, Server};
use super::people::sign_in;
use super::spaces::Space;

const ADMIN: &str = "agents/admin";
/// A provider key that must never appear in a prompt, a request or a log.
const PROVIDER_KEY: &str = "sk-stage2-provider-secret-0123456789abcdefghijklmnop";

/// GET /v1/agent/setup for one agent.
fn setup(space: &Space, agent: &str) -> Value {
    space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={agent}")).is(200).json()
}

/// One action, as the person of the space.
fn act(space: &Space, path: &str, body: &Value) -> Answer {
    space.server.post(&space.key, path, body)
}

/// A file on the server, as a folder entry.
fn keep(space: &Space, text: &str) -> Value {
    let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
    let sent = space.server.with(&space.key, "PUT", &format!("/v1/files/{sha}"), text.as_bytes());
    assert!(matches!(sent.status, 200 | 201), "{sent:?}");
    json!({"sha256": sha, "size": text.len()})
}

/// A new agent whose folder says that it works in a window, with a program that a person chose. Approved by the
/// same one-click yes that the page sends.
fn window_agent(space: &Space, name: &str, program: &str) -> Value {
    let files = json!({
        "AGENTS.md": keep(space, &format!("# {name}\n\n## Role\n\nWrites short notes.\n")),
        "agent.toml": keep(space, "place = \"writes\"\nwindow = true\n"),
    });
    let key = format!("agents/{name}");
    let push = json!({"artifacts": [{"key": key, "artifact": {"_artifact": {"title": name, "body": {"folder": files}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    let say = json!({"in": key, "what": {"page": {"program": program}}});
    space.server.post(&space.key, "/v1/do/collection.change", &say).is(200);
    let how = setup(space, &key);
    act(space, "/v1/do/agent.window", &json!({"agent": key, "saw": how["version"]})).is(200);
    setup(space, &key)
}

/// A browser of a person of the space, as the desktop app's window is.
fn cookie(space: &Space) -> String {
    sign_in(&space.server, &space.key)
}

fn next(space: &Space, cookie: &str) -> Value {
    let answer = space.server.ask(
        "GET",
        &format!("{}/v1/desktop/next", space.place),
        &[("Cookie", cookie), ("Accept", "application/json")],
        b"",
    );
    answer.is(200).json()
}

fn done(space: &Space, cookie: &str, body: &Value) -> Answer {
    let origin = format!("http://{}", space.server.address);
    space.server.ask(
        "POST",
        &format!("{}/v1/do/desktop.done", space.place),
        &[("Cookie", cookie), ("Origin", &origin), ("Content-Type", "application/json")],
        body.to_string().as_bytes(),
    )
}

/// A task for an agent, and its key.
fn give(space: &Space, name: &str, title: &str, agent: &str) -> String {
    let body = json!({"tasks": [{"name": name, "title": title, "goal": "Sum up.", "for": agent}]});
    let made = space.server.post(&space.key, "/v1/team/assign", &body).is(200).json();
    made["tasks"][0].as_str().unwrap().to_owned()
}

/// Whether a text holds a run that looks like a secret: 32 or more letters, digits, dashes or underscores.
fn looks_like_a_secret(text: &str) -> bool {
    text.split(|one: char| !(one.is_ascii_alphanumeric() || one == '_' || one == '-'))
        .any(|run| run.len() >= 32)
}

/// Everything that must never be in a prompt, a request or a log.
fn holds_no_secret(text: &str, space: &Space) {
    for part in [PROVIDER_KEY, space.key.as_str(), "people/ana", "fk_"] {
        assert!(!text.contains(part), "it holds `{part}`: {text}");
    }
    assert!(!looks_like_a_secret(text), "it holds a run that looks like a secret: {text}");
}

/// Scenario: agent-page: Admin before its yes
#[test]
fn admin_is_builtin_before_its_yes_and_the_click_is_the_yes() {
    let space = Space::start();
    let before = setup(&space, ADMIN);
    assert_eq!(
        (&before["runs"], &before["builtin"], &before["approved"], &before["version"]),
        (&json!(false), &json!(true), &json!(1), &json!(1))
    );
    assert_eq!(
        (&before["beside"], &before["desktop"], &before["start"]),
        (&json!([]), &json!(false), &json!(null))
    );
    assert_eq!(&before["computer"], &json!(null));
    let handbook = before["handbook"].as_str().unwrap().to_owned();
    assert!(handbook.contains("# admin") && handbook.contains("## Role"), "{handbook}");

    // The yes is the click: the version that the page read, by a person who may approve. The seed folder becomes
    // the kit's built-in agent, as a new approved version.
    act(&space, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": 1})).is(200);
    let after = setup(&space, ADMIN);
    assert_eq!((&after["version"], &after["approved"]), (&json!(2), &json!(2)), "{after}");
    assert_eq!((&after["runs"], &after["builtin"]), (&json!(true), &json!(true)));
    assert_eq!(after["handbook"], before["handbook"], "the person could read what they approved");
    // Its round comes with the same yes, and begins at once.
    let board = space.server.post(&space.key, "/v1/team/board", &json!({"questions": true})).is(200).json();
    let rounds =
        board["lines"].as_array().unwrap().iter().filter(|line| line["question"]["tool"] == "round").count();
    assert_eq!(rounds, 1, "{board}");
}

/// Scenario: agent-page: A window agent
#[test]
fn a_window_agent_is_not_builtin() {
    let space = Space::start();
    // A preset that a person put into a window no longer is Built-in.
    act(&space, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": 1})).is(200);
    let how = setup(&space, ADMIN);
    act(&space, "/v1/do/agent.window", &json!({"agent": ADMIN, "saw": how["version"]})).is(200);
    let now = setup(&space, ADMIN);
    assert_eq!((&now["runs"], &now["builtin"]), (&json!(false), &json!(false)));
    assert_eq!(now["approved"], now["version"]);

    // A new agent that a person brings in to work in Claude Code is not Built-in before its yes either.
    let how = window_agent(&space, "scribe", "claude-code");
    assert_eq!(
        (&how["runs"], &how["builtin"], &how["approved"]),
        (&json!(false), &json!(false), &how["version"])
    );
}

/// Scenario: built-in-agents: One click starts it
/// Scenario: built-in-agents: One request at a time
/// Scenario: built-in-agents: The desktop asks for work
/// Scenario: built-in-agents: The desktop takes each request once
/// Scenario: agent-onboarding: The click is the yes
/// Scenario: agent-page: The last start
#[test]
fn one_click_starts_an_approved_builtin_agent() {
    let space = Space::start();
    let taken = space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    assert_eq!(taken.json()["key"], "agents/researcher");
    let agent = "agents/researcher";
    let before = setup(&space, agent);
    assert_eq!(
        (&before["runs"], &before["builtin"], &before["approved"], &before["version"]),
        (&json!(true), &json!(true), &json!(null), &json!(1))
    );

    let cookie = cookie(&space);
    assert_eq!(next(&space, &cookie), json!({"requests": []}), "the desktop app watches for work");
    assert_eq!(setup(&space, agent)["desktop"], json!(true), "it is there now");

    // Not before the yes, and a stale version is not the yes.
    act(&space, "/v1/do/agent.start", &json!({"agent": agent})).refused(409, "needs_yes");
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 2})).refused(409, "conflict");
    assert_eq!(next(&space, &cookie), json!({"requests": []}), "nothing was recorded");
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": before["version"]})).is(200);
    let approved = setup(&space, agent);
    assert_eq!(approved["approved"], approved["version"]);
    assert_eq!(approved["start"], json!(null));

    // The click records one fixed request for the desktop app.
    let first = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200).json();
    assert_eq!(
        (&first["agent"], &first["desktop"], &first["queued"]),
        (&json!(agent), &json!(true), &json!(true))
    );
    let request = first["request"].clone();
    let id = request["id"].as_str().unwrap().to_owned();
    assert_eq!((&request["kind"], &request["agent"]), (&json!("runner-start"), &json!(agent)));
    assert_eq!(setup(&space, agent)["start"], json!({"state": "queued"}));

    // Another press while it waits keeps one request.
    let again = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200).json();
    assert_eq!(again["request"]["id"], first["request"]["id"], "one click starts one thing");
    assert_eq!(setup(&space, agent)["start"], json!({"state": "queued"}));

    // The desktop app takes it once.
    let got = next(&space, &cookie);
    assert_eq!(got["requests"].as_array().unwrap().len(), 1, "{got}");
    let shown = got["requests"][0].clone();
    assert_eq!(
        (&shown["id"], &shown["kind"], &shown["agent"]),
        (&json!(id), &json!("runner-start"), &json!(agent))
    );
    assert!(shown.get("program").is_none() && shown.get("prompt").is_none(), "{shown}");
    assert_eq!(next(&space, &cookie), json!({"requests": []}), "one request is taken once");
    assert_eq!(setup(&space, agent)["start"], json!({"state": "preparing"}));

    // It reports done, and then it stands as it was before.
    done(&space, &cookie, &json!({"id": id, "ok": true})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!(null));
    done(&space, &cookie, &json!({"id": id, "ok": true})).refused(404, "not_found");
}

/// Scenario: built-in-agents: Not before the yes
/// Scenario: built-in-agents: Not a built-in
/// Scenario: built-in-agents: No desktop app
#[test]
fn a_start_needs_the_yes_a_builtin_and_a_desktop() {
    let space = Space::start();
    let agent = "agents/researcher";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);

    // No desktop app is here, and the page reads that before it asks for a start.
    assert_eq!(setup(&space, agent)["desktop"], json!(false));
    act(&space, "/v1/do/agent.start", &json!({"agent": agent})).refused(409, "needs_yes");

    // After the yes, but still no desktop app: it says plainly where a built-in works.
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!(null));
    let refused = act(&space, "/v1/do/agent.start", &json!({"agent": agent}));
    refused.refused(409, "no_desktop");
    let said = refused.json();
    assert_eq!(said["desktop"], json!(false));
    let words = said["message"].as_str().unwrap();
    assert!(
        words.contains("Factkeep app") && words.contains("Mac") && words.contains("Claude Code"),
        "{words}"
    );
    assert_eq!(setup(&space, agent)["start"], json!(null), "a refusal records nothing");

    // A server where the desktop app watches can queue it.
    let cookie = cookie(&space);
    next(&space, &cookie);
    assert_eq!(setup(&space, agent)["desktop"], json!(true));
    act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200);

    // A window agent is not built-in, so the server does not start a runner for it.
    let _ = window_agent(&space, "scribe", "claude-code");
    let refused = act(&space, "/v1/do/agent.start", &json!({"agent": "agents/scribe"}));
    refused.refused(409, "not_built_in");
    assert!(refused.text().contains("window"), "{}", refused.text());

    // A folder that changed after the yes needs a new yes first.
    let how = setup(&space, ADMIN);
    act(&space, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": how["version"]})).is(200);
    let files = json!({
        "AGENTS.md": keep(&space, "# admin\n\n## Role\n\nI look after the seeds.\n"),
        "agent.toml": keep(&space, "place = \"writes\"\nruns = \"plugins/dsh\"\n"),
    });
    let push = json!({"artifacts": [{"key": ADMIN, "saw": 2, "artifact": {"_artifact": {"title": "admin", "body": {"folder": files}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    act(&space, "/v1/do/agent.start", &json!({"agent": ADMIN})).refused(409, "needs_yes");
}

/// Scenario: built-in-agents: Who may start it
/// Scenario: built-in-agents: Only a person's session
#[test]
fn only_a_person_starts_and_uses_the_desktop() {
    let space = Space::start();
    let agent = "agents/researcher";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let cookie = cookie(&space);
    next(&space, &cookie);

    // An agent's key, the login of a computer, and a person who may only read or work may not start it.
    let agent_key = space
        .server
        .post(&space.key, "/api/keys/add", &json!({"name": "agents/researcher", "role": "work"}))
        .is(200)
        .json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let computer = space
        .server
        .post(&space.key, "/v1/login/computer", &json!({"computer": "desk"}))
        .is(200)
        .json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let worker = space
        .server
        .post(&space.key, "/v1/do/key.add", &json!({"name": "people/bo", "role": "work"}))
        .is(200)
        .json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let reader = space
        .server
        .post(&space.key, "/api/keys/add", &json!({"name": "people/cy", "role": "read"}))
        .is(200)
        .json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    for key in [&agent_key, &computer, &worker, &reader] {
        space.server.post(key, "/v1/do/agent.start", &json!({"agent": agent})).refused(403, "forbidden");
    }
    // The desktop's own doors are for a person's session only.
    for key in [&agent_key, &computer] {
        let bearer = format!("Bearer {key}");
        space
            .server
            .ask("GET", &format!("{}/v1/desktop/next", space.place), &[("Authorization", &bearer)], b"")
            .refused(403, "forbidden");
    }
    let origin = format!("http://{}", space.server.address);
    let body = json!({"id": "none", "ok": true}).to_string();
    let bearer = format!("Bearer {agent_key}");
    space
        .server
        .ask(
            "POST",
            &format!("{}/v1/do/desktop.done", space.place),
            &[("Authorization", &bearer), ("Origin", &origin)],
            body.as_bytes(),
        )
        .refused(403, "forbidden");
    assert_eq!(next(&space, &cookie), json!({"requests": []}), "nothing was recorded");

    // Any person's session of the space may watch: a reader is a person too.
    let reader_cookie = sign_in(&space.server, &reader);
    assert_eq!(next(&space, &reader_cookie), json!({"requests": []}));
    assert_eq!(setup(&space, agent)["desktop"], json!(true));
    done(&space, &reader_cookie, &json!({"id": "none", "ok": true})).refused(404, "not_found");
}

/// Scenario: built-in-agents: Requests of another space
#[test]
fn desktop_requests_belong_to_one_space() {
    let space = Space::start();
    let agent = "agents/researcher";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let cookie = cookie(&space);
    next(&space, &cookie);
    let first = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200).json();
    let id = first["request"]["id"].as_str().unwrap().to_owned();

    // Another space of the same server has its own desktop, and hears nothing of this request.
    let other = space.server.post(&space.key, "/v1/spaces", &json!({"name": "Other"})).is(200).json();
    let other_key = other["secret"].as_str().unwrap().to_owned();
    let other_place = format!(
        "/s/{}",
        space.server.get_once(&other_key, "/v1/me").is(200).json()["workspace"].as_str().unwrap()
    );
    let other_cookie = sign_in(&space.server, &other_key);
    let their_next = space.server.ask(
        "GET",
        &format!("{other_place}/v1/desktop/next"),
        &[("Cookie", &other_cookie), ("Accept", "application/json")],
        b"",
    );
    assert_eq!(their_next.is(200).json(), json!({"requests": []}));
    // This space's desktop was not there for a while: wait, it is there from before, so it still gets it.
    let got = next(&space, &cookie);
    assert_eq!(got["requests"][0]["id"], json!(id));
    // The other space's session may not mark this space's request done.
    let refused = done(&space, &other_cookie, &json!({"id": id, "ok": true}));
    assert!(refused.status == 404 || refused.status == 403, "{}", refused.text());
}

/// Scenario: built-in-agents: The desktop says why not
/// Scenario: agent-onboarding: Open Claude Code
#[test]
fn the_desktop_says_why_not_and_a_new_request_clears_it() {
    let space = Space::start();
    let agent = "agents/researcher";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let cookie = cookie(&space);
    next(&space, &cookie);
    let started = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200).json();
    let id = started["request"]["id"].as_str().unwrap().to_owned();
    next(&space, &cookie);
    let says = "The DeepSeek Harness could not be downloaded. Check the network, then try Start again.";
    done(&space, &cookie, &json!({"id": id, "ok": false, "says": says})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!({"state": "failed", "says": says}));
    // The next press asks again, and the failure is gone.
    act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!({"state": "queued"}));

    // The same for a window agent whose program the desktop app could not open.
    let _ = window_agent(&space, "scribe", "claude-code");
    next(&space, &cookie);
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/scribe"})).is(200).json();
    assert_eq!(
        (&asked["program"], &asked["desktop"], &asked["opened"]),
        (&json!("claude-code"), &json!(true), &json!(true))
    );
    let got = next(&space, &cookie);
    let open = got["requests"].as_array().unwrap().iter().find(|one| one["kind"] == "open").unwrap().clone();
    assert_eq!((&open["program"], &open["prompt"]), (&json!("claude-code"), &asked["prompt"]));
    let id = open["id"].as_str().unwrap().to_owned();
    let says = "Claude Code is not installed. Install it, or copy the prompt.";
    done(&space, &cookie, &json!({"id": id, "ok": false, "says": says})).is(200);
    assert_eq!(setup(&space, "agents/scribe")["start"], json!({"state": "failed", "says": says}));
}

/// Scenario: agent-onboarding: The prompt joins the space and takes the work
/// Scenario: agent-wall: The prompt holds no key
/// Scenario: agent-onboarding: A program that Factkeep does not open
#[test]
fn the_prompt_joins_the_space_and_takes_the_waiting_work() {
    let space = Space::start();
    // A key is saved in Vault, and must never be in a prompt or a request.
    act(&space, "/v1/do/vault.add", &json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}))
        .is(200);
    let how = window_agent(&space, "scribe", "claude-code");
    assert_eq!((&how["builtin"], &how["runs"]), (&json!(false), &json!(false)));
    let setup_task = give(&space, "setup", "Set up this space", "agents/scribe");
    let report = give(&space, "report", "Write the report", "agents/scribe");
    assert!(setup_task.starts_with("sys/tasks/"), "{setup_task}");

    // No desktop app: the browser still gets the prompt, to copy it.
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/scribe"})).is(200).json();
    assert_eq!(
        (&asked["agent"], &asked["program"], &asked["desktop"], &asked["opened"]),
        (&json!("agents/scribe"), &json!("claude-code"), &json!(false), &json!(false))
    );
    let prompt = asked["prompt"].as_str().unwrap().to_owned();
    let address = format!("http://{}{}", space.server.address, space.place);
    let agent = "agents/scribe";
    for part in [
        "Seeds",
        address.as_str(),
        agent,
        &format!("factkeep login {address} --as {agent}"),
        "code",
        "handbook",
        &format!("{address}/w/{agent}"),
        "Set up this space",
        "Write the report",
        setup_task.as_str(),
        report.as_str(),
    ] {
        assert!(prompt.contains(part), "no `{part}` in the prompt: {prompt}");
    }
    assert!(
        prompt.find("Set up this space").unwrap() < prompt.find("Write the report").unwrap(),
        "the work of the new space comes first: {prompt}"
    );
    assert!(!prompt.contains("Ana"), "no person's name: {prompt}");
    holds_no_secret(&prompt, &space);

    // With the desktop app, one open request goes out, with its fixed program and the same prompt.
    let cookie = cookie(&space);
    next(&space, &cookie);
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/scribe"})).is(200).json();
    assert_eq!((&asked["desktop"], &asked["opened"]), (&json!(true), &json!(true)));
    let got = next(&space, &cookie);
    let requests = got["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 1, "{got}");
    let open = &requests[0];
    assert_eq!(
        (&open["kind"], &open["agent"], &open["program"]),
        (&json!("open"), &json!(agent), &json!("claude-code"))
    );
    assert_eq!(&open["prompt"], &asked["prompt"]);
    holds_no_secret(&got.to_string(), &space);
    let opened = open["id"].as_str().unwrap().to_owned();
    done(&space, &cookie, &json!({"id": opened, "ok": true})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!(null));

    // A program that Factkeep does not open keeps the prompt for the browser and sends no request.
    let _ = window_agent(&space, "other", "my-own-program");
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/other"})).is(200).json();
    assert_eq!(
        (&asked["program"], &asked["desktop"], &asked["opened"]),
        (&json!("another"), &json!(true), &json!(false))
    );
    assert!(asked["prompt"].as_str().unwrap().contains("agents/other"));
    assert_eq!(
        next(&space, &cookie),
        json!({"requests": []}),
        "nothing is sent for a program it cannot open"
    );

    // A built-in agent has no prompt; a window agent that is not approved yet says yes first.
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": "agents/researcher", "saw": 1})).is(200);
    act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/researcher"})).refused(409, "not_window");
    let files = json!({
        "AGENTS.md": keep(&space, "# later\n\n## Role\n\nWrites late.\n"),
        "agent.toml": keep(&space, "place = \"writes\"\nwindow = true\n"),
    });
    let push = json!({"artifacts": [{"key": "agents/later", "artifact": {"_artifact": {"title": "later", "body": {"folder": files}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/later"})).refused(409, "needs_yes");
}

/// Scenario: agent-onboarding: The prompt joins the space and takes the work
/// Scenario: agent-wall: The prompt holds no key
#[test]
fn the_prompt_of_a_new_space_carries_its_words_and_files() {
    let space = Space::start();
    let _ = window_agent(&space, "scribe", "claude-code");
    // The files that the person chose come in as the task's inputs.
    let sources = "space-builds/b1/sources";
    let files = json!({
        "notes/a.md": keep(&space, "# Notes\n\nThe tea is green.\n"),
        "notes/b.txt": keep(&space, "two bags a day\n"),
    });
    let input = json!({"artifacts": [{"key": sources, "artifact": {"_artifact": {"title": "Files for Seeds", "body": {"folder": files}}}}]});
    space.server.post(&space.key, "/v1/team/push", &input).is(200);
    // The task of a new space has a page of its own, with the words of the person.
    let long = format!("# Set up this space\n\n{}TAIL-MARKER", "keep ".repeat(300));
    let job = json!({"title": "Set up this space", "text": long, "writing": true, "plan": true, "inputs": [sources]});
    let made = act(&space, "/v1/do/job.begin", &job).is(200).json();
    let (task, version) = (made["task"].clone(), made["version"].clone());
    act(&space, "/v1/do/task.change", &json!({"task": task, "saw": version, "for": "agents/scribe"})).is(200);

    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": "agents/scribe"})).is(200).json();
    let prompt = asked["prompt"].as_str().unwrap().to_owned();
    // The words of the person are in the prompt, at most 1200 characters of the page.
    assert!(prompt.contains("What its page says") && prompt.contains("keep keep keep"), "{prompt}");
    assert!(!prompt.contains("TAIL-MARKER"), "the page is cut to 1200 characters: {prompt}");
    assert!(prompt.contains('…'), "the cut is marked: {prompt}");
    // The files that the person chose are named with the page that keeps them.
    assert!(prompt.contains("Files for Seeds"), "{prompt}");
    assert!(prompt.contains("notes/a.md") && prompt.contains("notes/b.txt"), "{prompt}");
    assert!(prompt.contains(sources), "{prompt}");
    holds_no_secret(&prompt, &space);
}

/// Scenario: marketplace: A preset comes built-in
/// Scenario: marketplace: Admin is not added again
#[test]
fn presets_come_builtin_and_admin_is_not_added_again() {
    let space = Space::start();
    // Admin is already in every space: taking it again is refused and writes nothing.
    let again = act(&space, "/v1/do/offer.take", &json!({"offer": "admin"}));
    again.refused(409, "exists");
    let versions = |key: &str| {
        let ask = json!({"keys": [key], "at": "latest"});
        space.server.post(&space.key, "/v1/store/history", &ask).is(200).json()["histories"][0]
            .as_array()
            .map_or(0, Vec::len)
    };
    assert_eq!(versions(ADMIN), 1, "nothing was written");

    // Each preset is one add and one click away: its folder names the built-in program, and the page reads it.
    for offer in ["researcher", "writer", "builder"] {
        let key = format!("agents/{offer}");
        let took = act(&space, "/v1/do/offer.take", &json!({"offer": offer})).is(200).json();
        assert_eq!(took["key"], key);
        let how = setup(&space, &key);
        assert_eq!(
            (&how["runs"], &how["builtin"], &how["approved"]),
            (&json!(true), &json!(true), &json!(null))
        );
        assert!(how["handbook"].is_string() && how["beside"] == json!([]));
    }
}

/// Scenario: agent-sessions: A start request is not a run
#[test]
fn a_start_request_is_not_a_run() {
    let space = Space::start();
    let agent = "agents/writer";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "writer"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let task = give(&space, "may", "May", agent);
    let cookie = cookie(&space);
    next(&space, &cookie);
    let started = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200).json();
    assert_eq!(started["queued"], json!(true));
    // The server itself starts nothing: no session, no claim, no login for the agent.
    let board = space.server.post(&space.key, "/v1/team/board", &json!({"stage": "claimed"})).is(200).json();
    assert_eq!(board["total"], json!(0), "{board}");
    let board = space.server.post(&space.key, "/v1/team/board", &json!({"stage": "ready"})).is(200).json();
    assert_eq!(board["lines"][0]["key"], json!(task), "{board}");
    let work = space.server.get_once(&space.key, &format!("/v1/work?agent={agent}")).is(200).json();
    assert_eq!(work["runs"], json!(false), "{work}");
    let logins = space.server.get_once(&space.key, "/v1/logins").is(200).json();
    assert!(
        !logins.to_string().contains("agents/researcher"),
        "no login for the agent before the runner starts: {logins}"
    );
}

/// Scenario: built-in-agents: The server starts again
#[test]
fn a_restart_loses_a_pending_request() {
    let space = Space::start();
    let agent = "agents/researcher";
    space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": "researcher"})).is(200);
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let cookie = cookie(&space);
    next(&space, &cookie);
    act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200);
    assert_eq!(setup(&space, agent)["start"], json!({"state": "queued"}));
    let Space { server, key, temp, place } = space;
    drop(server);
    // A new server on the same folder: the request and the desktop are gone, and the page can ask again.
    let server = Server::start(&temp.path().join("team"), &[]);
    let after = server.get_once(&key, &format!("{place}/v1/agent/setup?agent={agent}")).is(200).json();
    assert_eq!((&after["start"], &after["desktop"]), (&json!(null), &json!(false)), "{after}");
    assert_eq!(after["approved"], json!(1), "the yes is stored and stays");
}

/// Scenario: built-in-agents: No secret in a request
#[test]
fn a_desktop_request_holds_no_secret() {
    let space = Space::start();
    act(&space, "/v1/do/vault.add", &json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}))
        .is(200);
    let agent = ADMIN;
    act(&space, "/v1/do/agent.begin", &json!({"agent": agent, "saw": 1})).is(200);
    let cookie = cookie(&space);
    next(&space, &cookie);
    let started = act(&space, "/v1/do/agent.start", &json!({"agent": agent})).is(200);
    holds_no_secret(&started.text(), &space);
    let got = next(&space, &cookie);
    assert_eq!(got["requests"].as_array().unwrap().len(), 1);
    holds_no_secret(&got.to_string(), &space);
    let logs = space.server.log.lock().unwrap().join("\n");
    for part in [PROVIDER_KEY, space.key.as_str(), "fk_", "Bearer "] {
        assert!(!logs.contains(part), "the log holds `{part}`: {logs}");
    }
}
