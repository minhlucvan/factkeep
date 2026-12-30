//! The login of a computer and the login of an agent: who gets one, what it can do, and when it ends.

use std::collections::BTreeSet;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, HELLO, Server, commit, said};
use crate::keys::origin;
use crate::people::sign_in;

const COMPUTER: &str = "/v1/login/computer";
const AGENT: &str = "/v1/login/agent";
const DAY: i64 = 24 * 60 * 60 * 1000;

/// A login that was made: its line, its id and itself.
struct Login {
    line: Value,
    id: String,
    secret: String,
}

fn login(answer: Answer) -> Login {
    let made = answer.is(200).json();
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    Login { id: text(&made["key"]["id"]), secret: text(&made["secret"]), line: made["key"].clone() }
}

fn computer(server: &Server, key: &str) -> Login {
    login(server.post(key, COMPUTER, &json!({})))
}

fn ask_for(server: &Server, key: &str, name: &str) -> Answer {
    server.post(key, AGENT, &json!({"as": name}))
}

fn agent(server: &Server, key: &str, name: &str) -> Login {
    login(ask_for(server, key, name))
}

fn end(folder: &Folder, id: &str) {
    said(&["server", "key", "end", id, "--dir", folder.text()]);
}

fn keys(folder: &Folder) -> Vec<Value> {
    let listed = said(&["server", "key", "list", "--dir", folder.text(), "--json"]);
    serde_json::from_str::<Value>(&listed).unwrap()["keys"].as_array().unwrap().clone()
}

fn is_good(server: &Server, key: &str) -> bool {
    server.with(key, "GET", "/v1/me", b"").status == 200
}

/// Puts up instructions for an agent.
fn instruct(server: &Server, key: &str, name: &str) {
    let text = json!({"_artifact": {"title": "Work", "body": {"markdown": "Read, then write."}}});
    server.write(key, name, &text, "proposed").is(200);
}

fn millis(value: &Value) -> i64 {
    // The answer has the time as people read it, so the server's own reading is compared.
    let text = value.as_str().unwrap();
    let number = |part: &str| part.parse::<i64>().unwrap();
    let (date, time) = text.trim_end_matches('Z').split_once('T').unwrap();
    let [year, month, day] = date.split('-').map(number).collect::<Vec<_>>()[..] else { panic!("{text}") };
    let clock =
        time.split(':').map(|part| part.parse::<f64>().unwrap()).fold(0.0, |all, part| all * 60.0 + part);
    // Days since 1970, counted from March so that a leap day comes last.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = year * 365 + year / 4 - year / 100 + year / 400 + (month * 153 + 2) / 5 + day - 1 - 719_468;
    #[allow(clippy::cast_possible_truncation, reason = "a day has few milliseconds")]
    let clock = (clock * 1000.0).round() as i64;
    days * DAY + clock
}

/// What every route and tool does for one caller who may work and nothing more.
struct World<'a> {
    folder: &'a Folder,
    server: &'a Server,
    /// Someone who may manage, with their own key.
    ana: String,
    ana_id: String,
}

/// The routes that are written in the source of the server, with their methods left out.
fn routes_in_the_source() -> BTreeSet<String> {
    let source = |name: &str| {
        let path = format!("{}/../server/src/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(path).unwrap()
    };
    let mut found = BTreeSet::new();
    for name in ["routes.rs", "login.rs"] {
        let text = source(name);
        let after = text.split(".route(\"").skip(1);
        found.extend(after.map(|rest| rest.split('"').next().unwrap().to_owned()));
    }
    // Nothing is counted here: one lone quote in the source would hide every route after it.
    for part in source("web.rs").split('"') {
        if part.starts_with("/api/") && part.len() > 5 {
            found.insert(part.to_owned());
        }
    }
    found
}

impl World<'_> {
    /// Tries every route and tool, and checks that nothing was decided and no key was made or ended.
    fn try_everything(&self, key: &str, name: &str) {
        let Self { folder, server, ana, ana_id } = self;
        let writer = folder.key("acme", "agents/writer", "work").1;
        let place = name.replace('/', "-");
        let report = format!("reports/{place}");
        let text = json!({"_artifact": {"title": "A", "body": {"markdown": "A page"}}});
        server.write(&writer, &report, &text, "proposed").is(200);
        let said = json!({"key": report, "saw": 1, "act": "comment", "text": "Too short"});
        let comment = server.post(ana, "/v1/team/review", &said).is(200).json()["key"].clone();
        let task = json!({"tasks": [{"name": place, "title": "x", "goal": "x", "for": "agents/writer"}]});
        let task = server.post(ana, "/v1/team/assign", &task).is(200).json()["tasks"][0].clone();
        let held =
            server.post(&writer, "/v1/team/claim", &json!({"task": task})).is(200).json()["held"].clone();
        server.post(&writer, "/v1/team/ask", &json!({"held": held, "question": "Which one?"})).is(200);
        let story = server.post(ana, "/api/chain", &json!({"task": task})).is(200).json();
        let shown = server.with(ana, "GET", &format!("/api/artifact?key={report}"), b"").is(200).json();
        let before = (keys(folder), self.decided(&report, &task, &comment));

        let mine = json!({"tasks": [{"name": format!("{place}-own"), "title": "x", "goal": "x"}]});
        let mine = server.post(key, "/v1/team/assign", &mine).is(200).json()["tasks"][0].clone();
        let held = server.post(key, "/v1/team/claim", &json!({"task": mine})).is(200).json()["held"].clone();
        // Each write to a task counts its claim up.
        let later = |by: u64| json!({"task": held["task"], "claim": held["claim"].as_u64().unwrap() + by});
        let file = format!("/v1/files/{}", HELLO.1);
        let decide = |act: &str| json!({"key": report, "version": 1, "shown": shown["shown"], "act": act, "words": "No"});
        let judge = |act: &str| json!({"key": report, "saw": 1, "act": act, "text": "No"});
        let own = format!("notes/{place}");
        let page = format!("/api/page?key={report}");
        // Each route with something it would do for a person who may manage, and whether this caller gets it.
        let asks: Vec<(&str, &str, Value, u16)> = vec![
            ("GET", "/v1/me", Value::Null, 200),
            ("POST", COMPUTER, json!({}), 403),
            ("POST", "/v1/store/get", json!({"keys": [report]}), 200),
            ("POST", "/v1/store/history", json!({"keys": [report]}), 200),
            ("POST", "/v1/store/scan", json!({"page": {"limit": 9}}), 200),
            ("POST", "/v1/store/changed", json!({"after": 0, "limit": 9}), 200),
            ("POST", "/v1/store/commit", commit(&own, &json!(1), "proposed"), 200),
            ("POST", "/v1/store/commit", commit(&format!("{own}/b"), &json!(1), "supported"), 403),
            ("GET", &file, Value::Null, 200),
            ("POST", "/v1/team/inbox", json!({}), 200),
            (
                "POST",
                "/v1/team/push",
                json!({"held": held, "artifacts": [{"key": format!("{own}/c"), "saw": null, "artifact": text}]}),
                200,
            ),
            ("POST", "/v1/team/renew", json!({"held": later(1)}), 200),
            ("POST", "/v1/team/ask", json!({"held": later(2), "question": "x"}), 200),
            ("POST", "/v1/team/give_up", json!({"held": held, "note": "x"}), 409),
            (
                "POST",
                "/v1/team/answer",
                json!({"task": task, "saw": story["story"]["line"]["version"], "text": "x"}),
                403,
            ),
            // A question under a page is for a person to ask, to use and to close, and here is none to answer.
            (
                "POST",
                "/v1/team/ask_page",
                json!({"page": {"key": report, "version": 1}, "for": "agents/writer", "question": "x"}),
                if name.starts_with("agents/") { 400 } else { 200 },
            ),
            ("POST", "/v1/team/reply", json!({"held": held, "text": "x"}), 409),
            ("POST", "/v1/team/under", json!({"page": report}), 200),
            ("POST", "/v1/team/agents", json!({}), 200),
            ("POST", "/v1/team/member", json!({"agent": "agents/writer", "stands": "out"}), 403),
            ("POST", "/v1/team/today", json!({}), if name.starts_with("agents/") { 400 } else { 200 }),
            (
                "POST",
                "/v1/team/seen",
                json!({"upto": 1}),
                if name.starts_with("agents/") { 400 } else { 200 },
            ),
            ("POST", "/v1/team/journal", json!({}), 200),
            ("POST", "/v1/team/beginning", json!({}), 200),
            ("POST", "/v1/team/keep", json!({"question": task, "saw": 1, "page": 1, "text": "x"}), 400),
            (
                "POST",
                "/v1/team/make_work",
                json!({"question": task, "saw": 1, "title": "x", "goal": "x"}),
                400,
            ),
            ("POST", "/v1/team/close", json!({"question": task, "saw": 1}), 400),
            ("POST", "/v1/team/review", judge("approve"), 403),
            ("POST", "/v1/team/review", judge("refuse"), 403),
            ("POST", "/v1/team/outbox", json!({}), 200),
            ("POST", "/v1/team/tips", json!({}), 200),
            ("POST", "/v1/team/playbooks", json!({}), 200),
            ("POST", "/v1/team/runs", json!({}), 200),
            // It may do these three, but here is no approved playbook and no run.
            ("POST", "/v1/team/playbook", json!({"key": "playbooks/none"}), 404),
            ("POST", "/v1/team/run", json!({"run": "sys/runs/none"}), 404),
            ("POST", "/v1/team/start", json!({"playbook": "none", "scope": "notes"}), 400),
            ("POST", "/v1/team/skip", json!({"run": "sys/runs/none", "step": "x", "why": "x"}), 403),
            ("POST", "/v1/team/stop", json!({"run": "sys/runs/none", "why": "x"}), 403),
            ("POST", "/v1/team/task", json!({"task": task}), 200),
            ("POST", "/v1/team/board", json!({}), 200),
            ("POST", "/v1/team/changed", json!({"since": 0}), 200),
            ("POST", "/v1/team/tools", json!({}), 200),
            // It may ask, but here is no approved tool, and a plain task is no question.
            ("POST", "/v1/team/query", json!({"tool": "plugins/none/lines", "question": "x"}), 404),
            ("POST", "/v1/team/trigger", json!({"bundles": {}}), 200),
            ("POST", "/v1/team/queried", json!({"task": task}), 400),
            ("POST", "/api/chain", json!({"task": task}), 200),
            // There is no page in HTML here, so there is nothing to open in a frame.
            ("POST", "/api/frame", json!({"key": report, "version": 1}), 400),
            // It opens a page, and what it saves is only proposed, as with a push.
            ("GET", &page, Value::Null, 200),
            ("GET", "/api/pages", Value::Null, 200),
            ("GET", "/api/pages/find", Value::Null, 200),
            // It can read the things themselves, so also what they are called.
            ("POST", "/api/names", json!({"keys": ["teas/none"]}), 200),
            ("POST", "/api/collection", json!({"in": "teas"}), 200),
            (
                "POST",
                "/api/collection/save",
                json!({"in": own, "views": {"views": [{"name": "All", "layout": "list"}]}}),
                200,
            ),
            // It may change what a property is called, as it may change the views.
            (
                "POST",
                "/v1/do/collection.change",
                json!({"in": "teas", "try": true, "what": {"views": [{"id": "", "name": "All", "layout": "list"}]}}),
                200,
            ),
            ("POST", "/api/page/under", json!({"page": "teas/none"}), 404),
            (
                "POST",
                "/api/page/keep",
                json!({"key": "teas/none", "page": 1, "question": "sys/tasks/none", "saw": 1}),
                404,
            ),
            ("POST", "/api/page/trash", json!({"key": "teas/none", "saw": 1}), 404),
            ("POST", "/api/page/back", json!({"key": "teas/none", "saw": 1}), 404),
            // They are for the eyes of the person alone.
            ("GET", "/api/favourites", Value::Null, 403),
            ("POST", "/api/favourites/keep", json!({"key": report, "keep": true}), 403),
            ("GET", "/api/trash", Value::Null, 200),
            ("POST", "/api/trash/back", json!({"key": "teas/none", "saw": 1}), 404),
            ("POST", "/api/page/still", json!({"key": report, "saw": 1, "moved": []}), 403),
            ("POST", "/api/page/seen", json!({"key": "teas/none", "upto": 0}), 404),
            ("POST", "/api/page/field", json!({"key": "teas/none", "name": "a", "now": "b"}), 404),
            (
                "POST",
                "/api/page/save",
                json!({"key": format!("{own}/d"), "left": [{"node": {"type": "horizontalRule"}}]}),
                200,
            ),
            // Without a page and a file there is nothing to open.
            ("GET", "/v1/page/file/edit", Value::Null, 400),
            (
                "POST",
                "/v1/do/page.file.save",
                json!({"key": "agents/none", "path": "AGENTS.md", "saw": 1, "left": []}),
                404,
            ),
            ("POST", "/api/decide", decide("approve"), 403),
            ("POST", "/api/decide", decide("refuse"), 403),
            (
                "POST",
                "/api/comment",
                json!({"key": report, "version": 1, "shown": shown["shown"], "words": "Hm"}),
                403,
            ),
            ("POST", "/api/settle", json!({"key": comment}), 403),
            ("GET", "/api/agents", Value::Null, 200),
            ("GET", "/api/activity", Value::Null, 200),
            ("GET", "/api/tips", Value::Null, 200),
            ("GET", "/api/plugins", Value::Null, 200),
            ("GET", "/api/doubts", Value::Null, 200),
            ("GET", "/api/start", Value::Null, 200),
            ("POST", "/api/join", json!({"code": "BBBB-BBBB"}), 403),
            ("POST", "/api/join/allow", json!({"code": "BBBB-BBBB"}), 403),
            ("POST", "/api/join/refuse", json!({"code": "BBBB-BBBB"}), 403),
            ("GET", "/v1/spaces", Value::Null, 200),
            ("POST", "/v1/members", json!({}), 200),
            ("POST", "/v1/start", json!({"agent": "agents/plain"}), 200),
            ("POST", "/v1/members/role", json!({"name": "people/ana", "role": "manage"}), 403),
            ("POST", "/v1/spaces", json!({"name": "Mine"}), 403),
            ("GET", "/api/logins", Value::Null, 403),
            ("POST", "/api/logins/end", json!({"id": ana_id}), 403),
            ("GET", "/api/keys", Value::Null, 403),
            ("POST", "/api/keys/add", json!({"name": "people/eve", "role": "manage"}), 403),
            ("POST", "/api/keys/end", json!({"id": ana_id}), 403),
        ];
        // The rest answers without a key, has no such address, or is tried below in a way of its own.
        let elsewhere = [
            "/healthz",
            "/v1/join",
            "/v1/join/wait",
            "/begin",
            "/begin.js",
            "/begun.js",
            "/sign-in",
            "/sign-out",
            "/v1/{*rest}",
            "/mcp",
            "/v1/files/{sha}",
            "/v1/team/assign",
            "/v1/team/claim",
            AGENT,
            "/api/made",
            "/api/page",
            "/api/artifact",
        ];
        let tried: BTreeSet<String> =
            asks.iter().map(|ask| ask.1.to_owned()).chain(elsewhere.map(str::to_owned)).collect();
        let missing: Vec<_> =
            routes_in_the_source().into_iter().filter(|route| !tried.contains(route)).collect();
        assert!(missing.is_empty(), "say here what the login of a computer gets from {missing:?}");
        for (method, path, body, status) in &asks {
            let body = if body.is_null() { String::new() } else { body.to_string() };
            let bearer = format!("Bearer {key}");
            let headers = [("Authorization", &*bearer), ("X-Factkeep-Instance", "run-1")];
            let answer = server.ask(method, path, &headers, body.as_bytes());
            assert_eq!(answer.status, *status, "{name} {method} {path} {body}: {}", answer.text());
            if *status == 403 {
                answer.refused(403, "forbidden");
            }
        }
        // It reads what it could read as `/v1/page`, and only of its own space.
        let read = |key: &str| server.with(key, "GET", &format!("/api/artifact?key={report}"), b"");
        assert!(read(key).is(200).json()["properties"].is_array());
        for status in ["proposed", "supported"] {
            for act in ["approve", "refuse"] {
                let review = json!({"_review": {"act": act, "by": "people/ana", "text": "x"}});
                let raw = commit(&format!("sys/reviews/{report}/decision"), &review, status);
                server.post(key, "/v1/store/commit", &raw).refused(403, "forbidden");
            }
        }
        self.try_tools(key, &report, &task);
        self.try_the_page(key);
        assert_eq!((keys(folder), self.decided(&report, &task, &comment)), before);
    }

    /// Where the things stand that only a person may move.
    fn decided(&self, report: &str, task: &Value, comment: &Value) -> Value {
        let decision = format!("sys/reviews/{report}/decision");
        let ask = json!({"keys": [report, decision, task, comment]});
        self.server.post(&self.ana, "/v1/store/history", &ask).is(200).json()["histories"].clone()
    }

    fn try_tools(&self, key: &str, report: &str, task: &Value) {
        let listed = self.server.rpc(key, "tools/list", &json!({})).is(200).json();
        let tools = listed["result"]["tools"].as_array().unwrap().clone();
        assert!(tools.len() >= 12, "{listed}");
        for tool in tools {
            for given in [
                json!({}),
                json!({"key": report, "act": "approve", "saw": 1}),
                json!({"key": report, "value": 1, "status": "supported", "saw": 1}),
                json!({"changes": [{"key": report, "saw": 1, "set": {"status": "supported"}}]}),
                json!({"changes": [{"key": report, "saw": 1, "status": "supported"}]}),
                json!({"changes": [{"key": "sys/reviews/x/decision", "value": {"_review": {"act": "approve"}}}]}),
                json!({"task": task, "saw": 2, "text": "x"}),
                json!({"as": "agents/other"}),
            ] {
                let _ = self.server.tool(key, tool["name"].as_str().unwrap(), &given);
            }
        }
    }

    fn try_the_page(&self, key: &str) {
        let form = format!("key={key}");
        let page = self.server.ask("POST", "/sign-in", &origin(&self.server.address), form.as_bytes());
        assert!(page.header("set-cookie").is_none(), "{}", page.head);
        let page = page.is(403).text();
        assert!(page.contains("login --as agents/") && page.contains("name=\"key\""), "{page}");
        // It is the key of an agent or the login of a computer, and the words fit both.
        assert!(page.contains("belongs to an agent or to a computer. Sign in with your own key"), "{page}");
        assert!(!page.contains(key), "{page}");
    }
}

/// Scenario: server: Someone who may manage logs in
/// Scenario: server: A login is not swapped again
/// Scenario: server: An agent tries the page
#[test]
fn a_login_works_and_decides_nothing() {
    let folder = Folder::new();
    let (ana_id, ana) = folder.key("acme", "people/ana", "manage");
    let server = folder.serve();
    server.with(&ana, "PUT", &format!("/v1/files/{}", HELLO.1), HELLO.0).is(201);
    let laptop = computer(&server, &ana);
    let me = server.with(&laptop.secret, "GET", "/v1/me", b"").is(200).json();
    assert_eq!(
        (&me["name"], &me["role"], &me["workspace"]),
        (&json!("people/ana"), &json!("work"), &json!("acme"))
    );
    let helper = agent(&server, &laptop.secret, "agents/helper");
    let direct = agent(&server, &ana, "agents/direct");
    let by_hand = folder.key("acme", "agents/by-hand", "work").1;
    let world = World { folder: &folder, server: &server, ana, ana_id };
    world.try_everything(&laptop.secret, "people/ana");
    world.try_everything(&helper.secret, "agents/helper");
    world.try_everything(&direct.secret, "agents/direct");
    world.try_everything(&by_hand, "agents/by-hand");
    // What it writes has the name of the person, and only proposes.
    let wrote = server.post(&world.ana, "/v1/store/get", &json!({"keys": ["notes/people-ana"]})).json();
    let wrote = &wrote["records"][0];
    assert_eq!(
        (&wrote["by"]["person"], &wrote["fact"]["status"]),
        (&json!("people/ana"), &json!("proposed"))
    );
    // The person's own key still does all of it.
    let approve = json!({"key": "reports/people-ana", "saw": 1, "act": "approve"});
    server.post(&world.ana, "/v1/team/review", &approve).is(200);
}

/// Scenario: server: A login is not swapped again
#[test]
fn a_login_lasts_no_longer_than_it_may() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "read").1;
    let args = ["--workspace", "acme", "--name", "people/bo", "--role", "approve", "--days", "3"];
    let bo = said(&[&["server", "key", "add", "--dir", folder.text()], &args[..]].concat());
    let server = folder.serve();
    let ends = |login: &Login| millis(&login.line["ends_at"]) - millis(&login.line["made_at"]);
    let laptop = computer(&server, &ana);
    assert_eq!((ends(&laptop), &laptop.line["role"]), (90 * DAY, &json!("read")));
    // The key that it came from ends sooner.
    let short = computer(&server, bo.trim());
    assert!((2 * DAY..=3 * DAY).contains(&ends(&short)), "{}", short.line);
    let helper = agent(&server, &short.secret, "agents/helper");
    assert_eq!(helper.line["ends_at"], short.line["ends_at"]);
    let shown = server.with(&helper.secret, "GET", "/v1/me", b"").is(200).json();
    assert_eq!(shown["ends_at"], short.line["ends_at"]);
    // Nobody chooses how long.
    server.post(&ana, COMPUTER, &json!({"days": 3650})).refused(400, "invalid");
    server.post(&ana, COMPUTER, &json!({"role": "manage"})).refused(400, "invalid");
}

/// Scenario: server: An agent of someone who is logged in
#[test]
fn an_agent_gets_a_name_of_its_own() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let laptop = computer(&server, &ana);
    let researcher = agent(&server, &laptop.secret, "agents/researcher");
    assert_eq!(researcher.line["parent"], json!(laptop.id));
    let me = server.with(&researcher.secret, "GET", "/v1/me", b"").is(200).json();
    for (field, wanted) in
        [("name", "agents/researcher"), ("role", "work"), ("workspace", "acme"), ("owner", "people/ana")]
    {
        assert_eq!((&me[field], &researcher.line[field]), (&json!(wanted), &json!(wanted)), "{field}");
    }
    server.write(&researcher.secret, "team/spend", &json!(1), "proposed").is(200);
    let wrote = server.post(&ana, "/v1/store/get", &json!({"keys": ["team/spend"]})).json();
    let by = &wrote["records"][0]["by"];
    assert_eq!((&by["agent"], &by["person"]), (&json!("agents/researcher"), &Value::Null));
    let log = server.log.lock().unwrap().join("\n");
    assert!(log.contains("acme agents/researcher of people/ana"), "{log}");
    let bare = [&laptop.secret[3..], &researcher.secret[3..]];
    assert!(!bare.iter().any(|secret| log.contains(secret)), "{log}");
    for (path, bytes) in crate::client::everything(&folder.path) {
        assert!(!bare.iter().any(|secret| crate::client::contains(&bytes, secret)), "{}", path.display());
    }
    // The person is still who they were.
    assert_eq!(server.with(&laptop.secret, "GET", "/v1/me", b"").json()["name"], "people/ana");
}

#[test]
fn only_the_name_of_an_agent_can_be_asked_for() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let laptop = computer(&server, &ana);
    let long = format!("agents/{}", "x".repeat(200));
    for name in [
        "people/bo",
        "people/ana",
        "agents",
        "agents/",
        "sys/x",
        "agents/../people/bo",
        "Agents/a",
        "",
        &long,
    ] {
        for key in [&ana, &laptop.secret] {
            ask_for(&server, key, name).refused(400, "invalid");
        }
    }
    server.post(&laptop.secret, AGENT, &json!({})).refused(400, "invalid");
    server.post(&laptop.secret, AGENT, &json!({"as": "agents/a", "role": "manage"})).refused(400, "invalid");
    server
        .post(&laptop.secret, AGENT, &json!({"as": "agents/a", "owner": "people/bo"}))
        .refused(400, "invalid");
    for path in [COMPUTER, AGENT] {
        server.ask("POST", path, &[], b"{\"as\": \"agents/a\"}").refused(401, "no_key");
    }
    assert_eq!(keys(&folder).len(), 2);
}

/// Scenario: server: The name belongs to someone else
#[test]
fn a_name_stays_with_its_owner() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "approve").1;
    let cy = folder.key("acme", "people/cy", "manage").1;
    let elsewhere = folder.key("beta", "people/bo", "work").1;
    let server = folder.serve();
    let (first, second) = (computer(&server, &ana), computer(&server, &ana));
    let (other, manager) = (computer(&server, &bo), computer(&server, &cy));
    let name = "agents/researcher";
    let made = agent(&server, &first.secret, name);
    // They may work with it on both of their computers.
    let again = agent(&server, &second.secret, name);
    assert!(is_good(&server, &made.secret) && is_good(&server, &again.secret));
    let refused = |key: &str| {
        let answer = ask_for(&server, key, name);
        answer.refused(409, "taken");
        assert!(answer.text().contains("choose another name"), "{}", answer.text());
    };
    // The login of a computer manages nothing, also that of someone who may.
    [&other.secret, &bo, &manager.secret].into_iter().for_each(|key| refused(key));
    for id in [&made.id, &again.id, &first.id, &second.id] {
        end(&folder, id);
        refused(&other.secret);
    }
    // Another workspace has names of its own.
    agent(&server, &elsewhere, name);

    let taken = agent(&server, &cy, name);
    assert_eq!(taken.line["owner"], "people/cy");
    refused(&computer(&server, &ana).secret);
    refused(&ana);
    agent(&server, &manager.secret, name);
}

/// Scenario: server: The name was made by hand
#[test]
fn a_name_made_by_hand_is_for_who_may_manage() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let bo = folder.key("acme", "people/bo", "work").1;
    let cy = folder.key("acme", "people/cy", "manage").1;
    folder.key("acme", "agents/by-hand", "work");
    let (ended, by_hand) = folder.key("acme", "agents/ended", "read");
    end(&folder, &ended);
    let server = folder.serve();
    let laptop = computer(&server, &ana);
    instruct(&server, &bo, "agents/instructed");
    // Someone else wrote the first version, and they wrote the last one.
    instruct(&server, &bo, "agents/both");
    let text = json!({"_artifact": {"title": "Mine", "body": {"markdown": "Now mine."}}});
    let next = json!({
        "writes": [{"key": "agents/both", "fact": {"value": text, "kind": "observed", "status": "proposed"}}],
        "expected": [{"key": "agents/both", "version": 1}],
    });
    server.post(&ana, "/v1/store/commit", &next).is(200);
    assert!(!is_good(&server, &by_hand));
    for name in ["agents/by-hand", "agents/ended", "agents/instructed", "agents/both"] {
        for key in [&laptop.secret, &ana] {
            ask_for(&server, key, name).refused(409, "taken");
        }
        assert_eq!(agent(&server, &cy, name).line["owner"], "people/cy", "{name}");
    }

    // What they and their own agents put up is no obstacle.
    instruct(&server, &laptop.secret, "agents/own");
    agent(&server, &laptop.secret, "agents/own");
    let lead = agent(&server, &laptop.secret, "agents/lead");
    instruct(&server, &lead.secret, "agents/reader");
    agent(&server, &laptop.secret, "agents/reader");
    // For someone else, the same words are.
    instruct(&server, &lead.secret, "agents/checker");
    ask_for(&server, &bo, "agents/checker").refused(409, "taken");
    // A plain fact says nothing about who an agent is.
    server.write(&bo, "agents/plain", &json!(1), "proposed").is(200);
    agent(&server, &laptop.secret, "agents/plain");
}

/// Scenario: server: Two ask for one free name
#[test]
fn one_of_two_gets_a_free_name() {
    let folder = Folder::new();
    let people = ["people/ana", "people/bo"].map(|name| folder.key("acme", name, "work").1);
    let server = folder.serve();
    let logins = people.map(|key| computer(&server, &key).secret);
    for round in 0..20 {
        let name = format!("agents/racer-{round}");
        let answers: Vec<(usize, Answer)> = thread::scope(|scope| {
            let (server, name, logins) = (&server, &name, &logins);
            let asks: Vec<_> = (0..8)
                .map(|number| scope.spawn(move || (number % 2, ask_for(server, &logins[number % 2], name))))
                .collect();
            asks.into_iter().map(|ask| ask.join().unwrap()).collect()
        });
        let winners: BTreeSet<_> =
            answers.iter().filter(|(_, answer)| answer.status == 200).map(|(person, _)| *person).collect();
        assert_eq!(winners.len(), 1, "round {round}");
        for (person, answer) in &answers {
            if !winners.contains(person) {
                answer.refused(409, "taken");
            } else {
                assert_eq!(answer.status, 200, "{}", answer.text());
            }
        }
    }
}

/// Scenario: server: Someone who may only read
/// Scenario: server: An agent asks for another agent
#[test]
fn who_makes_no_agent() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/bo", "read").1;
    let by_hand = folder.key("acme", "agents/by-hand", "work").1;
    let server = folder.serve();
    let laptop = computer(&server, &ana);
    let helper = agent(&server, &laptop.secret, "agents/helper");
    let before = keys(&folder).len() + 1;
    let looks = computer(&server, &reader);
    for name in ["agents/new", "agents/helper", "agents/by-hand"] {
        for key in [&reader, &looks.secret, &helper.secret, &by_hand] {
            ask_for(&server, key, name).refused(403, "forbidden");
        }
    }
    assert_eq!(keys(&folder).len(), before);
}

/// Scenario: server: Names without end
#[test]
fn a_person_owns_at_most_200_names() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "manage").1;
    let server = folder.serve();
    let laptop = computer(&server, &ana);
    let first = agent(&server, &laptop.secret, "agents/a-0");
    (1..200).for_each(|number| drop(agent(&server, &laptop.secret, &format!("agents/a-{number}"))));
    for key in [&laptop.secret, &ana] {
        let answer = ask_for(&server, key, "agents/one-more");
        answer.refused(400, "invalid");
        assert!(answer.text().contains("200"), "{}", answer.text());
    }
    // An ended name counts, those they own still open, and others are not held up.
    end(&folder, &first.id);
    ask_for(&server, &laptop.secret, "agents/one-more").refused(400, "invalid");
    agent(&server, &laptop.secret, "agents/a-0");
    agent(&server, &bo, "agents/one-more");
    // What someone took from them is theirs no more.
    agent(&server, &bo, "agents/a-1");
    agent(&server, &laptop.secret, "agents/instead");
    ask_for(&server, &laptop.secret, "agents/and-more").refused(400, "invalid");
}

/// Scenario: server: A person leaves
#[test]
fn all_that_came_from_a_key_ends_with_it() {
    let folder = Folder::new();
    let (id, ana) = folder.key("acme", "people/ana", "manage");
    let bo = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    let computers = [computer(&server, &ana), computer(&server, &ana)];
    let agents = [0, 1].map(|at| agent(&server, &computers[at].secret, &format!("agents/on-{at}")));
    let direct = agent(&server, &ana, "agents/direct");
    let others = [computer(&server, &bo).secret, agent(&server, &bo, "agents/of-bo").secret, bo];
    let all =
        [&computers[0], &computers[1], &agents[0], &agents[1], &direct].map(|login| login.secret.as_str());
    let late = commit("team/late", &json!(1), "proposed").to_string().into_bytes();
    let name = br#"{"as": "agents/late"}"#;
    let coming: Vec<_> =
        [(all[2], "/v1/store/commit", &late[..]), (all[0], AGENT, name), (&ana, COMPUTER, b"{}")]
            .into_iter()
            .map(|(key, path, body)| (half(&server, key, path, body), body))
            .collect();
    thread::scope(|scope| {
        let waits: Vec<_> = all
            .iter()
            .flat_map(|key| {
                let server = &server;
                [
                    scope.spawn(move || server.post(key, "/v1/team/inbox", &json!({"wait": 60}))),
                    scope.spawn(move || {
                        server.post(key, "/v1/team/changed", &json!({"since": 0, "wait": 60}))
                    }),
                    scope.spawn(move || {
                        server.rpc(key, "tools/call", &json!({"name": "inbox", "arguments": {"wait": 50}}))
                    }),
                ]
            })
            .collect();
        thread::sleep(Duration::from_millis(500));
        let start = Instant::now();
        end(&folder, &id);
        all.iter().for_each(|key| server.with(key, "GET", "/v1/me", b"").refused(401, "no_key"));
        for wait in waits {
            let said = wait.join().unwrap().text();
            assert!(said.contains("no_key"), "{said}");
        }
        assert!(start.elapsed() < Duration::from_secs(8), "{:?}", start.elapsed());
    });
    for (mut stream, body) in coming {
        std::io::Write::write_all(&mut stream, &body[1..]).unwrap();
        Answer::read(stream, false).unwrap().refused(401, "no_key");
    }
    others.iter().for_each(|key| assert!(is_good(&server, key)));
    // The list says so too, and nothing new came of it.
    for key in keys(&folder) {
        let gone = key["name"] == "people/ana" || key["owner"] == "people/ana";
        assert_eq!(key["ended_at"].is_string(), gone, "{key}");
    }
    assert_eq!(keys(&folder).len(), 9);
}

/// Sends a request but for all of its body after the first byte.
fn half(server: &Server, key: &str, path: &str, body: &[u8]) -> std::net::TcpStream {
    let mut stream = server.connect();
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {key}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    std::io::Write::write_all(&mut stream, &[head.as_bytes(), &body[..1]].concat()).unwrap();
    stream
}

/// Scenario: server: One computer is lost
#[test]
fn the_other_computer_goes_on() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let (lost, kept) = (computer(&server, &ana), computer(&server, &ana));
    let name = "agents/researcher";
    let (gone, stays) = (agent(&server, &lost.secret, name), agent(&server, &kept.secret, name));
    end(&folder, &lost.id);
    server.with(&lost.secret, "GET", "/v1/me", b"").refused(401, "no_key");
    server.with(&gone.secret, "GET", "/v1/me", b"").refused(401, "no_key");
    for key in [&kept.secret, &stays.secret, &ana] {
        assert!(is_good(&server, key));
    }
    // One agent ends alone.
    end(&folder, &stays.id);
    assert!(!is_good(&server, &stays.secret) && is_good(&server, &kept.secret));
    agent(&server, &kept.secret, name);
}

/// Someone who signed in to the page.
struct Page<'a> {
    server: &'a Server,
    cookie: String,
}

impl<'a> Page<'a> {
    fn new(server: &'a Server, key: &str) -> Self {
        Self { server, cookie: sign_in(server, key) }
    }

    fn get(&self, path: &str) -> Value {
        crate::people::get(self.server, &self.cookie, path).is(200).json()
    }

    fn end(&self, id: &str) -> Answer {
        let headers = [("Cookie", self.cookie.as_str()), origin(&self.server.address)[0]];
        self.server.ask("POST", "/api/logins/end", &headers, json!({"id": id}).to_string().as_bytes())
    }
}

/// Scenario: team-app: A person looks at the agents
#[test]
fn each_agent_names_its_owner() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let cy = folder.key("acme", "people/cy", "manage").1;
    let di = folder.key("acme", "people/di", "read").1;
    let (gone, _) = folder.key("acme", "agents/gone", "work");
    let hand = folder.key("acme", "agents/by-hand", "work").1;
    // It has a key and nothing else: no description, no task and no login.
    let (quiet, _) = folder.key("acme", "agents/quiet", "read");
    folder.key("beta", "agents/quiet-elsewhere", "work");
    let elsewhere = folder.key("beta", "people/eve", "work").1;
    let server = folder.serve();
    end(&folder, &gone);
    let laptop = computer(&server, &ana);
    let mine = agent(&server, &laptop.secret, "agents/mine");
    agent(&server, &ana, "agents/taken");
    agent(&server, &cy, "agents/taken");
    agent(&server, &elsewhere, "agents/elsewhere");
    for name in ["agents/by-hand", "agents/gone", "agents/nobody"] {
        instruct(&server, &hand, name);
    }
    // Everyone sees whose agent it is, also who may only read.
    let shown = || {
        let agents = Page::new(&server, &di).get("/api/agents")["agents"].as_array().unwrap().clone();
        let mut all: Vec<_> = agents
            .iter()
            .map(|agent| {
                (agent["key"].as_str().unwrap().to_owned(), agent["owner"].clone(), agent["by_hand"].clone())
            })
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let line = |name: &str, owner: Value, by_hand: bool| (name.to_owned(), owner, json!(by_hand));
    let mut wanted = vec![
        line("agents/by-hand", Value::Null, true),
        line("agents/gone", Value::Null, false),
        line("agents/mine", json!("people/ana"), false),
        line("agents/nobody", Value::Null, false),
        line("agents/quiet", Value::Null, true),
        line("agents/taken", json!("people/cy"), false),
    ];
    assert_eq!(shown(), wanted);
    end(&folder, &mine.id);
    end(&folder, &quiet);
    wanted.remove(4);
    wanted.remove(2);
    assert_eq!(shown(), wanted);
}

/// Scenario: server: Two computers of one person
/// Scenario: team-app: A person ends their own computer
/// Scenario: team-app: A person tries to end what is not theirs
#[test]
fn a_person_sees_and_ends_only_their_own_logins() {
    let folder = Folder::new();
    let (ana_id, ana) = folder.key("acme", "people/ana", "work");
    let (bo_id, bo) = folder.key("acme", "people/bo", "manage");
    let elsewhere = folder.key("beta", "people/ana", "work").1;
    let hand = folder.key("acme", "agents/by-hand", "work").0;
    let server = folder.serve();
    let laptop = login(server.post(&ana, COMPUTER, &json!({"computer": "Ana's <laptop>"})));
    let desk = computer(&server, &ana);
    let on_laptop = ["agents/a", "agents/b"].map(|name| agent(&server, &laptop.secret, name));
    let on_desk = agent(&server, &desk.secret, "agents/a");
    let direct = agent(&server, &ana, "agents/direct");
    let others = [computer(&server, &bo), agent(&server, &bo, "agents/of-bo"), computer(&server, &elsewhere)];
    let page = Page::new(&server, &ana);

    let agent_line =
        |login: &Login| json!({"id": login.id, "name": login.line["name"], "made_at": login.line["made_at"]});
    let computer_line = |login: &Login, computer: Value, agents: Vec<Value>| {
        json!({"id": login.id, "kind": "computer", "name": "people/ana", "computer": computer,
            "made_at": login.line["made_at"], "ends_at": login.line["ends_at"], "agents": agents})
    };
    let desk_line = computer_line(&desk, Value::Null, vec![agent_line(&on_desk)]);
    let laptop_line =
        computer_line(&laptop, json!("Ana's <laptop>"), on_laptop.iter().map(agent_line).collect());
    let mut seen = page.get("/api/logins");
    // Two of the same moment may stand in any order.
    seen["logins"].as_array_mut().unwrap().sort_by_key(|line| line["computer"].is_null());
    assert_eq!(seen, json!({"logins": [laptop_line, desk_line], "agents": [agent_line(&direct)]}));

    let unknown = page.end("nothing");
    unknown.refused(404, "not_found");
    for id in others.iter().map(|login| &login.id).chain([&ana_id, &bo_id, &hand]) {
        let refused = page.end(id);
        assert_eq!((refused.status, refused.text()), (404, unknown.text()));
    }
    assert!(others.iter().all(|login| is_good(&server, &login.secret)));

    let mut ended = page.end(&laptop.id).is(200).json()["ended"].as_array().unwrap().clone();
    let mut wanted = [&laptop, &on_laptop[0], &on_laptop[1]].map(|login| json!(login.id)).to_vec();
    [&mut ended, &mut wanted].into_iter().for_each(|ids| ids.sort_by_key(Value::to_string));
    assert_eq!(ended, wanted);
    let gone = [&laptop, &on_laptop[0], &on_laptop[1]];
    assert!(gone.iter().all(|login| !is_good(&server, &login.secret)));
    assert!([&desk, &on_desk, &direct].iter().all(|login| is_good(&server, &login.secret)));
    // What ended already is not there any more, and one agent ends alone.
    gone.iter().for_each(|login| page.end(&login.id).refused(404, "not_found"));
    assert_eq!(page.end(&on_desk.id).is(200).json(), json!({"ended": [on_desk.id]}));
    assert_eq!(page.get("/api/logins")["logins"], json!([computer_line(&desk, Value::Null, vec![])]));

    // Who may manage sees all of them, and what each is.
    let all = Page::new(&server, &bo).get("/api/keys");
    let kind = |id: &str| {
        let line = all["keys"].as_array().unwrap().iter().find(|line| line["id"] == id).unwrap();
        (line["kind"].clone(), line["owner"].clone(), line["parent"].clone())
    };
    assert_eq!(kind(&ana_id), (json!("hand"), Value::Null, Value::Null));
    assert_eq!(kind(&desk.id), (json!("computer"), json!("people/ana"), json!(ana_id)));
    assert_eq!(kind(&on_desk.id), (json!("agent"), json!("people/ana"), json!(desk.id)));
}

#[test]
fn a_computer_has_a_name_that_fits_on_a_line() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    for wrong in [json!(""), json!("a\nb"), json!(" a"), json!("x".repeat(201)), json!(7)] {
        server.post(&ana, COMPUTER, &json!({"computer": wrong})).refused(400, "invalid");
    }
    assert_eq!(keys(&folder).len(), 1);
    assert_eq!(computer(&server, &ana).line["computer"], Value::Null);
}

/// Scenario: server: A name is taken while others use it
#[test]
fn whoever_takes_a_name_hears_of_the_keys_that_go_on() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let cy = folder.key("acme", "people/cy", "manage").1;
    let elsewhere = folder.key("beta", "people/ana", "work").1;
    let name = "agents/researcher";
    let server = folder.serve();
    let made = |key: &str, name: &str| {
        let answer = ask_for(&server, key, name).is(200).json();
        (answer["earlier"].clone(), answer["key"]["id"].as_str().unwrap().to_owned())
    };
    let mine: Vec<_> = (0..3).map(|_| agent(&server, &ana, name)).collect();
    agent(&server, &ana, "agents/other");
    agent(&server, &elsewhere, name);
    end(&folder, &mine[0].id);
    let hand = folder.key("acme", name, "work").1;
    // The owner took nothing, so there is nothing to say.
    assert_eq!(made(&ana, name).0, Value::Null);
    let (earlier, taken) = made(&cy, name);
    assert_eq!(earlier["keys"], json!([{"owner": null, "keys": 1}, {"owner": "people/ana", "keys": 3}]));
    let said = earlier["message"].as_str().unwrap();
    for part in [
        "4 earlier keys",
        "still work",
        "3 of people/ana",
        "1 made by hand",
        "/agents",
        "factkeep server key end",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert!(is_good(&server, &mine[1].secret) && is_good(&server, &hand));
    // The way it names ends them, and the new key goes on.
    let old = keys(&folder)
        .into_iter()
        .filter(|key| key["workspace"] == "acme" && key["name"] == name && key["id"] != json!(taken));
    old.for_each(|key| end(&folder, key["id"].as_str().unwrap()));
    assert!(!is_good(&server, &mine[1].secret) && !is_good(&server, &hand));
    assert_eq!(made(&cy, name).0, Value::Null);

    // Whoever takes it back hears of the others only, and not of their own two keys.
    let di = folder.key("acme", "people/di", "manage").1;
    assert_eq!(made(&di, name).0["keys"], json!([{"owner": "people/cy", "keys": 2}]));
    let back = made(&cy, name).0;
    assert_eq!(back["keys"], json!([{"owner": "people/di", "keys": 1}]));
    assert!(
        back["message"].as_str().unwrap().starts_with("1 earlier key of this name still works: "),
        "{back}"
    );

    // One that has only ended keys has nobody to name.
    let (ended, _) = folder.key("acme", "agents/ended", "work");
    end(&folder, &ended);
    assert_eq!(made(&cy, "agents/ended").0, Value::Null);
}

/// Scenario: server: A person looks from their computer at what waits
#[test]
fn a_computer_shows_what_waits_for_its_person() {
    let folder = Folder::new();
    let (ana_id, ana) = folder.key("acme", "people/ana", "approve");
    let bo = folder.key("acme", "people/bo", "work").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let text = json!({"_artifact": {"title": "A", "body": {"markdown": "A page"}}});
    server.write(&writer, "reports/a", &text, "proposed").is(200);
    server.write(&writer, "team/spend", &json!(1), "proposed").is(200);
    let task = json!({"tasks": [{"name": "a", "title": "x", "goal": "x"}]});
    server.post(&ana, "/v1/team/assign", &task).is(200);
    let held = server.post(&writer, "/v1/team/claim", &json!({})).is(200).json()["held"].clone();
    server.post(&writer, "/v1/team/ask", &json!({"held": held, "question": "Which one?"})).is(200);

    let inbox = |key: &str| server.post(key, "/v1/team/inbox", &json!({})).is(200).json();
    let own = inbox(&ana);
    assert_eq!(own["person"]["questions_total"], 1);
    assert_eq!((&own["person"]["artifacts_total"], &own["person"]["facts_total"]), (&json!(1), &json!(1)));
    assert_eq!(own["decide_at"], Value::Null, "whoever may decide needs no other place");
    let laptop = computer(&server, &ana);
    let seen = inbox(&laptop.secret);
    assert_eq!((&seen["person"], &seen["decide_at"]), (&own["person"], &json!("/")));
    assert_eq!(seen["you"]["role"], "work");
    let waited = server.post(&laptop.secret, "/v1/team/inbox", &json!({"wait": 1})).is(200).json();
    assert_eq!(waited["person"], own["person"]);

    let agents = [agent(&server, &laptop.secret, "agents/a"), agent(&server, &ana, "agents/b")];
    let [below, direct] = agents.map(|login| login.secret);
    let others = [below, direct, computer(&server, &bo).secret, bo, writer];
    for key in &others {
        let seen = inbox(key);
        assert_eq!((&seen["person"], &seen["decide_at"]), (&Value::Null, &Value::Null), "{}", seen["you"]);
    }
    let judge = json!({"key": "reports/a", "saw": 1, "act": "approve"});
    server.post(&laptop.secret, "/v1/team/review", &judge).refused(403, "forbidden");
    end(&folder, &ana_id);
    server.post(&laptop.secret, "/v1/team/inbox", &json!({})).refused(401, "no_key");
}

/// Begins to read a file and stops, so that it stays on its way.
fn begin_to_read(server: &Server, key: &str, path: &str) -> std::net::TcpStream {
    let mut stream = server.connect();
    let head = format!("GET {path} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\n\r\n");
    std::io::Write::write_all(&mut stream, head.as_bytes()).unwrap();
    let mut start = [0; 12];
    std::io::Read::read_exact(&mut stream, &mut start).unwrap();
    assert_eq!(&start, b"HTTP/1.1 200");
    stream
}

/// Scenario: server: Someone logs in again and again
#[test]
fn more_logins_give_no_larger_share() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let bo = folder.key("acme", "people/bo", "work").1;
    let elsewhere = folder.key("beta", "people/ana", "work").1;
    let hand = folder.key("acme", "agents/by-hand", "work").1;
    let server = folder.serve();
    // Larger than what the system takes from the server before anyone reads it.
    let bytes = vec![7_u8; 20 * 1024 * 1024];
    let path = "/v1/files/92bfec7ec8cf2f28a714e46dcce73e643a632e5613aea37245cf56c9689f9ff9";
    for key in [&ana, &elsewhere] {
        server.with(key, "PUT", path, &bytes).is(201);
    }
    let read = |key: &str| begin_to_read(&server, key, path);
    let busy = |key: &str| server.with(key, "GET", path, b"").refused(429, "busy");

    let laptops = [computer(&server, &ana), computer(&server, &ana)];
    let same = [0, 1].map(|at| agent(&server, &laptops[at].secret, "agents/same").secret);
    let mut open: Vec<_> = (0..64).map(|number| read(&same[number % 2])).collect();
    same.iter().for_each(|key| busy(key));
    busy(&agent(&server, &laptops[1].secret, "agents/same").secret);
    // Another name has a share of its own, until the person has all that one may have.
    let other = agent(&server, &laptops[0].secret, "agents/other").secret;
    open.extend((0..64).map(|_| read(&other)));
    let third = agent(&server, &laptops[0].secret, "agents/third").secret;
    [&third, &laptops[0].secret, &ana].into_iter().for_each(|key| busy(key));
    for key in [&bo, &hand, &elsewhere] {
        open.push(read(key));
    }
    open.truncate(64);
    let start = Instant::now();
    while server.with(&third, "HEAD", path, b"").status != 200 {
        assert!(start.elapsed() < Duration::from_secs(20), "the places do not come back");
        thread::sleep(Duration::from_millis(50));
    }
    busy(&same[0]);
}

/// Scenario: server: One login of a busy name ends
#[test]
fn an_ended_login_is_not_kept_by_the_others_of_its_name() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let name = "agents/researcher";
    let (busy, gone) = (agent(&server, &ana, name), agent(&server, &ana, name));
    let stop = std::sync::atomic::AtomicBool::new(false);
    thread::scope(|scope| {
        let wait = scope.spawn(|| server.post(&gone.secret, "/v1/team/inbox", &json!({"wait": 15})));
        let asks = scope.spawn(|| {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                server.post(&busy.secret, "/v1/team/board", &json!({})).is(200);
            }
        });
        thread::sleep(Duration::from_millis(500));
        let start = Instant::now();
        end(&folder, &gone.id);
        let said = wait.join();
        let took = start.elapsed();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        asks.join().unwrap();
        let said = said.unwrap().text();
        assert!(said.contains("no_key"), "{said}");
        assert!(took < Duration::from_secs(6), "{took:?}");
    });
}
