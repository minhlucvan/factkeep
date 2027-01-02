//! The described way to look after keys, logins, computers at the door, the team, and what a person keeps at hand.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;
use crate::reads::look;

fn works(server: &Server, key: &str) -> bool {
    server.with(key, "GET", "/v1/me", b"").status == 200
}

fn secret(answer: &Value) -> String {
    answer["secret"].as_str().unwrap().to_owned()
}

/// As the app of today sends it.
fn browser(server: &Server, key: &str, path: &str, ask: &Value) -> Answer {
    let cookie = sign_in(server, key);
    let origin = origin(&server.address);
    let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
    server.ask("POST", path, &headers, ask.to_string().as_bytes())
}

#[test]
fn a_key_is_made_and_ended() {
    let folder = Folder::new();
    let lead = folder.key("acme", "people/cy", "manage").1;
    let (other_id, other) = folder.key("beta", "people/bo", "read");
    let server = folder.serve();
    let made = act(&server, &lead, "key.add", &json!({"name": "people/ana", "role": "approve", "days": 9}));
    let made = made.is(200).json();
    let ana = secret(&made);
    assert_eq!((&made["key"]["name"], &made["key"]["role"]), (&json!("people/ana"), &json!("approve")));
    assert!(made["commit"].is_u64() && works(&server, &ana), "{made}");
    assert!(!look(&server, &lead, "keys").is(200).text().contains(&ana), "the secret is said once");

    // An agent never gets a strong key, and whoever may only approve makes none.
    let strong = json!({"name": "agents/writer", "role": "approve"});
    act(&server, &lead, "key.add", &strong).refused(400, "invalid");
    act(&server, &ana, "key.add", &json!({"name": "people/x", "role": "read"})).refused(403, "forbidden");
    act(&server, &ana, "key.end", &json!({"id": made["key"]["id"]})).refused(403, "forbidden");

    // Another space has keys too, and nobody here learns of them.
    act(&server, &lead, "key.end", &json!({"id": other_id})).refused(404, "not_found");
    act(&server, &lead, "key.end", &json!({"id": "none"})).refused(404, "not_found");
    assert!(works(&server, &other));
    let own = look(&server, &lead, "keys").json()["yours"].clone();
    act(&server, &lead, "key.end", &json!({"id": own})).refused(400, "invalid");
    let ended = act(&server, &lead, "key.end", &json!({"id": made["key"]["id"]})).is(200).json();
    assert!(ended["key"]["ended_at"].is_string() && !works(&server, &ana), "{ended}");
}

#[test]
fn a_computer_and_an_agent_log_in_and_are_ended() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let bo = folder.key("acme", "people/bo", "work").1;
    let reader = folder.key("acme", "people/guest", "read").1;
    let server = folder.serve();
    let made = act(&server, &ana, "login.computer", &json!({"computer": "At home"})).is(200).json();
    let computer = secret(&made);
    assert_eq!((&made["key"]["computer"], &made["key"]["role"]), (&json!("At home"), &json!("work")));
    act(&server, &computer, "login.computer", &json!({})).refused(403, "forbidden");
    act(&server, &ana, "login.computer", &json!({"computer": "two\nlines"})).refused(400, "invalid");

    let made_agent = act(&server, &computer, "login.agent", &json!({"as": "agents/writer"})).is(200).json();
    let agent = secret(&made_agent);
    assert_eq!(made_agent["key"]["name"], "agents/writer");
    act(&server, &agent, "login.agent", &json!({"as": "agents/other"})).refused(403, "forbidden");
    act(&server, &reader, "login.agent", &json!({"as": "agents/other"})).refused(403, "forbidden");
    act(&server, &bo, "login.agent", &json!({"as": "agents/writer"})).refused(409, "taken");
    act(&server, &bo, "login.agent", &json!({"as": "people/x"})).refused(400, "invalid");

    let id = &made["key"]["id"];
    act(&server, &bo, "login.end", &json!({"id": id})).refused(404, "not_found");
    act(&server, &agent, "login.end", &json!({"id": id})).refused(403, "forbidden");
    let ended = act(&server, &ana, "login.end", &json!({"id": id})).is(200).json();
    let mut gone: Vec<&Value> = ended["ended"].as_array().unwrap().iter().collect();
    gone.sort_by_key(|one| *one != id);
    assert_eq!(gone, [id, &made_agent["key"]["id"]], "what came from it ends with it");
    assert!(!works(&server, &computer) && !works(&server, &agent) && works(&server, &ana));
}

#[test]
fn a_person_lets_a_computer_in() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "read").1;
    let server = folder.serve();
    let computer = secret(&act(&server, &ana, "login.computer", &json!({})).is(200).json());
    let knock = || {
        let ask = json!({"computer": "Den"}).to_string();
        let waits = server.ask("POST", "/v1/join", &[], ask.as_bytes()).is(200).json();
        (json!({"code": waits["code"]}), json!({"secret": waits["secret"]}).to_string())
    };
    let hears = |wait: &str| server.ask("POST", "/v1/join/wait", &[], wait.as_bytes()).is(200).json();
    let (code, wait) = knock();
    let door = act(&server, &ana, "join.look", &code).is(200).json();
    assert_eq!(door["computer"], "Den");
    assert!(door["ends_at"].is_string(), "{door}");
    // The login of a computer cannot let in the next one.
    for action in ["join.look", "join.allow", "join.refuse"] {
        act(&server, &computer, action, &code).refused(403, "forbidden");
    }
    assert_eq!(hears(&wait)["state"], "waiting");
    act(&server, &ana, "join.allow", &code).is(200);
    let allowed = hears(&wait);
    assert_eq!(allowed["state"], "allowed");
    assert!(works(&server, &secret(&allowed)));
    act(&server, &ana, "join.allow", &code).refused(404, "not_found");

    let (code, wait) = knock();
    act(&server, &ana, "join.refuse", &code).is(200);
    assert_eq!(hears(&wait)["state"], "refused");
}

#[test]
fn an_agent_is_placed_and_a_person_gets_a_role() {
    let folder = Folder::new();
    let (ana, bo) =
        (folder.key("acme", "people/ana", "approve").1, folder.key("acme", "people/bo", "work").1);
    let lead = folder.key("acme", "people/cy", "manage").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let out = json!({"agent": "agents/writer", "stands": "out"});
    act(&server, &bo, "member.place", &out).refused(403, "forbidden");
    let line = act(&server, &ana, "member.place", &out).is(200).json();
    assert_eq!((&line["agent"], &line["stands"]), (&json!("agents/writer"), &json!("out")));
    act(&server, &agent, "page.save", &json!({"key": "notes/x", "text": "x"})).refused(403, "out");

    let role = json!({"name": "people/bo", "role": "approve"});
    act(&server, &ana, "member.role", &role).refused(403, "forbidden");
    let done = act(&server, &lead, "member.role", &role).is(200).json();
    assert_eq!((&done["name"], &done["role"]), (&role["name"], &role["role"]));
    act(&server, &bo, "member.place", &json!({"agent": "agents/writer", "stands": "team"})).is(200);
    // The last one who looks after the space stays, in this way and in the app of today.
    let less = json!({"name": "people/cy", "role": "work"});
    act(&server, &lead, "member.role", &less).refused(409, "last_one");
    server.post(&lead, "/v1/members/role", &less).refused(409, "last_one");
    act(&server, &lead, "member.role", &json!({"name": "people/none", "role": "read"}))
        .refused(404, "not_found");
}

#[test]
fn a_page_is_kept_at_hand_by_its_id() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/guest", "read").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let page = act(&server, &ana, "page.save", &json!({"key": "notes/tea", "text": "Tea"})).is(200).json();
    let kept = |key: &str| {
        let found = look(&server, key, "favourites").is(200).json()["favourites"].clone();
        found.as_array().unwrap().iter().map(|one| one["key"].clone()).collect::<Vec<_>>()
    };
    act(&server, &reader, "favourite.keep", &json!({"id": page["id"], "keep": true})).is(200);
    act(&server, &reader, "favourite.keep", &json!({"key": "notes", "keep": true})).is(200);
    assert_eq!((kept(&reader), kept(&ana)), (vec![json!("notes/tea"), json!("notes")], Vec::new()));
    act(&server, &reader, "favourite.keep", &json!({"id": page["id"], "keep": false})).is(200);
    assert_eq!(kept(&reader), [json!("notes")]);
    act(&server, &reader, "favourite.keep", &json!({"key": "notes/none", "keep": true}))
        .refused(404, "unknown_name");
    act(&server, &agent, "favourite.keep", &json!({"key": "notes", "keep": true})).refused(403, "forbidden");
    act(&server, &reader, "favourite.keep", &json!({"keep": true})).refused(400, "invalid");
}

#[test]
fn one_property_changes_and_a_page_is_shown() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let text = "---\nkind:  green # ours\nleft: 90\n---\nMild\n";
    let mut ids = Vec::new();
    for key in ["teas/zhu", "teas/app"] {
        ids.push(
            act(&server, &ana, "page.save", &json!({"key": key, "text": text})).is(200).json()["id"].clone(),
        );
    }
    let ask = json!({"id": ids[0], "name": "left", "was": "90", "now": "80"});
    let set = act(&server, &ana, "page.set", &ask).is(200).json();
    assert_eq!((&set["key"], &set["version"], &set["id"]), (&json!("teas/zhu"), &json!(2), &ids[0]));
    browser(
        &server,
        &ana,
        "/api/page/field",
        &json!({"key": "teas/app", "name": "left", "was": "90", "now": "80"}),
    )
    .is(200);
    let text_of = |key: &str| {
        look(&server, &ana, &format!("page?key={key}")).is(200).json()["text"]["markdown"].clone()
    };
    assert_eq!(text_of("teas/zhu"), text.replace("90", "80"));
    assert_eq!(text_of("teas/app"), text_of("teas/zhu"), "both ways write the same");
    let late = json!({"id": ids[0], "name": "left", "was": "90", "now": "70"});
    act(&server, &ana, "page.set", &late).refused(409, "both");

    let html = json!({"_artifact": {"title": "Look", "body": {"html": "<h1>Tea</h1>"}}});
    server.write(&ana, "teas/look", &html, "proposed").is(200);
    let shown = act(&server, &ana, "page.show", &json!({"key": "teas/look", "version": 1})).is(200).json();
    let frame = shown["frame"].as_str().unwrap();
    assert!(server.with(&ana, "GET", frame, b"").is(200).text().contains("<h1>Tea</h1>"));
    act(&server, &ana, "page.show", &json!({"key": "teas/zhu", "version": 1})).refused(400, "invalid");
    act(&server, &ana, "page.show", &json!({"key": "teas/none", "version": 1})).refused(404, "unknown_name");
}

#[test]
fn a_person_makes_one_more_space() {
    let folder = Folder::new();
    let lead = folder.key("acme", "people/cy", "manage").1;
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let made = act(&server, &lead, "space.add", &json!({"name": "Seeds"})).is(200).json();
    assert_eq!((&made["name"], &made["you"]), (&json!("Seeds"), &json!("people/cy")));
    assert!(works(&server, &secret(&made)));
    act(&server, &lead, "space.add", &json!({"name": " "})).refused(400, "invalid");
    act(&server, &ana, "space.add", &json!({"name": "Mine"})).refused(403, "forbidden");
}

/// Every action of the table, so a new one is looked at by itself. The content is no JSON, so an answer about it would
/// mean that someone read it.
#[test]
fn no_action_is_taken_for_a_foreign_page() {
    let folder = Folder::new();
    let lead = folder.key("acme", "people/cy", "manage").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &lead);
    // A person who opens a blank workspace in the app puts the starter pages there once, and nothing else.
    server.ask("GET", "/v1/me", &[("Cookie", cookie.as_str())], b"").is(200);
    let kept = || {
        let keys = look(&server, &lead, "keys").is(200).json()["keys"].as_array().unwrap().len();
        let spaces = look(&server, &lead, "spaces").is(200).text();
        (keys, spaces, look(&server, &lead, "changes").is(200).json()["changed"].clone())
    };
    let before = kept();
    let ask = |action: &str, origin: Option<(&str, &str)>, body: &str| {
        let headers: Vec<_> = [("Cookie", cookie.as_str())].into_iter().chain(origin).collect();
        server.ask("POST", action, &headers, body.as_bytes())
    };
    let foreign = |action: &str, body: &str| {
        for from in [None, Some("https://evil.example"), Some("null")] {
            let refused = ask(action, from.map(|from| ("Origin", from)), body);
            refused.refused(403, "forbidden");
            assert!(refused.text().contains("did not come from the page"), "{action}: {}", refused.text());
        }
    };
    let described = server.ask("GET", "/v1/openapi.json", &[], b"").is(200).json();
    let paths = described["paths"].as_object().unwrap().keys();
    let actions: Vec<&String> = paths.filter(|path| path.starts_with("/v1/do/")).collect();
    assert!(actions.len() >= 40, "only {} actions are described", actions.len());
    for action in actions {
        foreign(action, "{");
        // From the page itself, it is the content that is wrong.
        let own = ask(action, Some(origin(&server.address)[0]), "{");
        assert!(!own.text().contains("did not come from the page"), "{action}: {}", own.text());
    }
    // Those that would give a secret, with a content that is right.
    for (action, body) in [
        ("key.add", json!({"name": "people/x", "role": "read"})),
        ("login.computer", json!({})),
        ("login.agent", json!({"as": "agents/x"})),
        ("space.add", json!({"name": "Mine"})),
    ] {
        foreign(&format!("/v1/do/{action}"), &body.to_string());
    }
    assert_eq!(kept(), before);
}

/// A secret stands in one answer, which nothing on the way may keep, and nowhere else.
#[test]
fn a_secret_is_in_one_answer_alone() {
    let folder = Folder::new();
    let lead = folder.key("acme", "people/cy", "manage").1;
    let server = folder.serve();
    let mut secrets = Vec::new();
    for (action, body) in [
        ("key.add", json!({"name": "people/x", "role": "read"})),
        ("login.computer", json!({"computer": "Den"})),
        ("login.agent", json!({"as": "agents/x"})),
        ("space.add", json!({"name": "Mine"})),
    ] {
        let made = act(&server, &lead, action, &body).is(200);
        assert_eq!(made.header("cache-control"), Some("no-store"), "{action}");
        assert!(made.header("etag").is_none(), "{action}");
        secrets.push(secret(&made.json()));
    }
    let mut said = String::new();
    for secret in &secrets {
        // It asks for something that it may not do, for nothing that there is, and in a way that nobody reads.
        for (action, body) in
            [("key.add", "{\"name\": \"people/y\", \"role\": \"read\"}"), ("none", "{}"), ("page.save", "{")]
        {
            let answer = server.with(secret, "POST", &format!("/v1/do/{action}"), body.as_bytes());
            said += &answer.text();
        }
        // A key that is nearly right.
        said += &server.with(&format!("{secret}x"), "GET", "/v1/me", b"").is(401).text();
    }
    for read in ["keys", "logins", "changes", "spaces"] {
        said += &look(&server, &lead, read).is(200).text();
    }
    said += &server.log.lock().unwrap().join("\n");
    assert!(said.contains("/v1/do/key.add"), "the log is looked at: {said}");
    for secret in &secrets {
        assert!(!said.contains(secret.as_str()), "a secret is said again");
    }
}
