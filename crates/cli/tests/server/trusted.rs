//! Trusted HTML pages and views: who may run scripts, what their frame reaches, and the bridge their scripts call.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};

const VIEW: &str = "views/seed-map";
const PAGE: &str = "pages/hello";
const SCRIPT_PAGE: &str =
    "<!doctype html><html><head></head><body><script>document.body.dataset.ran = '1'</script></body></html>";

fn page(key: &str, title: &str, body: &Value) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": body}}})
}

struct World {
    _folder: Folder,
    server: Server,
    ana: String,
    ben: String,
    guest: String,
    agent: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let ana = key("people/ana", "approve");
        let ben = key("people/ben", "work");
        let guest = key("people/guest", "read");
        let agent = key("agents/sorter", "work");
        let server = folder.serve();
        let has = json!({"format": 2, "properties": [
            {"id": "r", "name": "Row", "field": "row", "type": "words"},
            {"id": "v", "name": "Variety", "field": "variety", "type": "words"},
        ]});
        let gives = json!({"format": 2, "gives": {"type": {"key": "types/bed"}}});
        let pages = json!([
            page("types/bed", "Bed", &json!({"markdown": "A bed.\n"})),
            page("types/bed/collection.views", "Views", &json!({"json": has})),
            page("beds/collection.views", "Views", &json!({"json": gives})),
        ]);
        server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        for (name, row, variety) in [("north", "north", "kale"), ("south", "south", "leek")] {
            let text = format!("---\nrow: {row}\nvariety: {variety}\n---\n\nA bed.\n");
            act(
                &server,
                &ana,
                "page.save",
                &json!({"key": format!("beds/{name}"), "title": name, "text": text}),
            )
            .is(200);
        }
        let all = Self { _folder: folder, server, ana, ben, guest, agent };
        all.html_page(PAGE, "Hello", SCRIPT_PAGE);
        all
    }

    fn push(&self, who: &str, artifacts: Value) -> Answer {
        self.server.post(who, "/v1/team/push", &json!({"artifacts": artifacts}))
    }

    fn upload(&self, who: &str, text: &str) -> Value {
        let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
        self.server.with(who, "PUT", &format!("/v1/files/{sha}"), text.as_bytes()).is(201);
        json!({"sha256": sha, "size": text.len()})
    }

    fn html_page(&self, key: &str, title: &str, html: &str) -> Answer {
        let artifact = json!({"_artifact": {"title": title, "body": {"html": html}}});
        self.push(&self.agent, json!([{"key": key, "artifact": artifact}]))
    }

    fn save_view(&self, may_reach: &[&str], file: &str) -> Answer {
        let reach = may_reach.iter().map(|one| format!("\"{one}\"")).collect::<Vec<_>>().join(", ");
        let view = format!(
            "view = 1\ntitle = \"Where our seed grows\"\nmay_reach = [{reach}]\n\n[read.beds]\nkind = \"bed\"\nfields = [\"title\", \"Variety\", \"Row\"]\n\n[[show]]\nlook = \"html\"\nfile = \"{file}\"\n"
        );
        let index = "<!doctype html><html><head><title>Map</title></head><body><div id=\"map\"></div><script type=\"module\" src=\"app.js\"></script><script>window.built = 1</script></body></html>";
        let app = "window.map = true;";
        let files = json!({
            "view.toml": self.upload(&self.agent, &view),
            "README.md": self.upload(&self.agent, "# Where our seed grows\n"),
            "index.html": self.upload(&self.agent, index),
            "app.js": self.upload(&self.agent, app),
        });
        let artifact = json!({"_artifact": {"title": "Where our seed grows", "body": {"folder": files}}});
        let saved = self.push(&self.agent, json!([{"key": VIEW, "artifact": artifact}]));
        if saved.status == 200 {
            act(&self.server, &self.ana, "view.approve", &json!({"view": VIEW, "version": 1})).is(200);
        }
        saved
    }

    fn trust(&self, who: &str, key: &str, version: u64, who_for: &str, trusted: bool) -> Answer {
        act(
            &self.server,
            who,
            "trust.set",
            &json!({"key": key, "version": version, "for": who_for, "trusted": trusted}),
        )
    }

    fn trust_state(&self, who: &str, key: &str, version: u64) -> Value {
        self.server
            .with(who, "GET", &format!("/v1/trust/script?key={key}&version={version}"), b"")
            .is(200)
            .json()
    }

    fn frame(&self, who: &str, key: &str, version: u64) -> String {
        let open = json!({"key": key, "version": version});
        let origin = format!("http://{}", self.server.address);
        let auth = format!("Bearer {who}");
        let headers = [
            ("Authorization", auth.as_str()),
            ("Origin", origin.as_str()),
            ("Content-Type", "application/json"),
        ];
        let answer = self.server.ask("POST", "/api/frame", &headers, open.to_string().as_bytes()).is(200);
        answer.json()["frame"].as_str().unwrap().to_owned()
    }

    fn get_frame(&self, who: &str, path: &str) -> Answer {
        let auth = format!("Bearer {who}");
        self.server.ask("GET", path, &[("Authorization", &auth)], b"")
    }

    fn bridge(&self, path: &str) -> Answer {
        self.server.ask("GET", path, &[], b"")
    }
}

fn policy(answer: &Answer) -> String {
    answer.header("content-security-policy").unwrap().to_owned()
}

/// Scenario: trusted-html: Nobody said anything
#[test]
fn nobody_said_anything_means_no_scripts() {
    let all = World::new();
    let state = all.trust_state(&all.ben, PAGE, 1);
    assert_eq!((&state["runs"], &state["kind"]), (&json!(false), &json!("page")), "{state}");
    assert_eq!(state["may_reach"], json!([]), "{state}");
    assert_eq!((&state["can"]["me"], &state["can"]["everybody"]), (&json!(true), &json!(false)));
    let address = all.frame(&all.ben, PAGE, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    let closed = policy(&framed);
    assert!(closed.starts_with("sandbox; default-src 'none'"), "{closed}");
    assert!(!closed.contains("allow-scripts"), "{closed}");
    assert!(framed.text().contains("dataset.ran"));
}

/// Scenario: trusted-html: For me
/// Scenario: trusted-html: It looks for the login
#[test]
fn for_me_runs_only_for_that_person() {
    let all = World::new();
    let trusted = all.trust(&all.ben, PAGE, 1, "me", true).is(200).json();
    assert_eq!((&trusted["runs"], &trusted["mine"]), (&json!(true), &json!(true)), "{trusted}");
    let address = all.frame(&all.ben, PAGE, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    let open = policy(&framed);
    assert!(open.starts_with("sandbox allow-scripts;"), "{open}");
    assert!(!open.contains("allow-same-origin"), "{open}");
    assert!(framed.header("set-cookie").is_none());
    // Ana did not trust it for herself, so for her it is still closed.
    assert_eq!(all.trust_state(&all.ana, PAGE, 1)["runs"], json!(false));
    let ana_frame = all.get_frame(&all.ana, &address).is(200);
    assert!(policy(&ana_frame).starts_with("sandbox; default-src 'none'"));
}

/// Scenario: trusted-html: For everybody
#[test]
fn for_everybody_needs_approve_and_is_not_approval() {
    let all = World::new();
    let refused = all.trust(&all.ben, PAGE, 1, "everybody", true);
    refused.refused(403, "forbidden");
    assert_eq!(all.trust_state(&all.ben, PAGE, 1)["runs"], json!(false));
    let trusted = all.trust(&all.ana, PAGE, 1, "everybody", true).is(200).json();
    assert_eq!(
        (&trusted["runs"], &trusted["everybody"]["by"]),
        (&json!(true), &json!("people/ana")),
        "{trusted}"
    );
    assert_eq!(all.trust_state(&all.ben, PAGE, 1)["runs"], json!(true));
    let address = all.frame(&all.ben, PAGE, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    assert!(policy(&framed).starts_with("sandbox allow-scripts;"), "{}", framed.text());
    // Trust is no approval: the page still waits for a yes.
    let record = all.server.post(&all.ana, "/v1/store/get", &json!({"keys": [PAGE]})).is(200).json();
    assert_eq!(record["records"][0]["fact"]["status"], json!("proposed"), "{record}");
    let decision = all
        .server
        .post(&all.ana, "/v1/store/get", &json!({"keys": [format!("sys/reviews/{PAGE}/decision")]}))
        .is(200)
        .json();
    assert_eq!(decision["records"][0], Value::Null, "{decision}");
}

/// Scenario: trusted-html: A new version
#[test]
fn a_new_version_is_not_trusted() {
    let all = World::new();
    all.trust(&all.ana, PAGE, 1, "everybody", true).is(200);
    let next = json!({"key": PAGE, "saw": 1, "artifact": {"_artifact": {"title": "Hello again", "body": {"html": SCRIPT_PAGE}}}});
    all.push(&all.agent, json!([next])).is(200);
    assert_eq!(all.trust_state(&all.ana, PAGE, 1)["runs"], json!(true));
    assert_eq!(all.trust_state(&all.ana, PAGE, 2)["runs"], json!(false));
    let address = all.frame(&all.ben, PAGE, 2);
    let framed = all.get_frame(&all.ben, &address).is(200);
    assert!(policy(&framed).starts_with("sandbox; default-src 'none'"));
}

/// Scenario: trusted-html: An agent trusts it
#[test]
fn an_agent_cannot_trust_by_any_door() {
    let all = World::new();
    let refused = all.trust(&all.agent, PAGE, 1, "me", true);
    refused.refused(403, "forbidden");
    let write = json!({
        "writes": [{"key": format!("sys/trusts/{PAGE}/agents/sorter"), "fact": {
            "value": {"_script_trust": {"version": 1, "by": "agents/sorter", "for": "me", "trusted": true}},
            "kind": "asserted", "status": "supported"
        }}],
        "expected": [{"key": format!("sys/trusts/{PAGE}/agents/sorter"), "version": null}]
    });
    let stored = all.server.post(&all.agent, "/v1/store/commit", &write);
    assert!(stored.status >= 400, "{}", stored.text());
    assert_eq!(all.trust_state(&all.ben, PAGE, 1)["runs"], json!(false));
    assert_eq!(all.trust_state(&all.guest, PAGE, 1)["runs"], json!(false));
}

/// Scenario: trusted-html: Taken back
#[test]
fn taken_back_stops_the_scripts() {
    let all = World::new();
    all.trust(&all.ana, PAGE, 1, "everybody", true).is(200);
    let gone = all.trust(&all.ana, PAGE, 1, "everybody", false).is(200).json();
    assert_eq!((&gone["runs"], &gone["mine"]), (&json!(false), &json!(false)), "{gone}");
    assert_eq!(all.trust_state(&all.ben, PAGE, 1)["runs"], json!(false));
    let address = all.frame(&all.ben, PAGE, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    assert!(policy(&framed).starts_with("sandbox; default-src 'none'"));
}

/// Scenario: trusted-html: Rows that are not named
/// Scenario: trusted-html: The rights of whoever looks
/// Scenario: trusted-html: It asks the server by itself
#[test]
fn a_trusted_view_serves_named_reads_and_polls_for_changes() {
    let all = World::new();
    all.save_view(&["https://cdn.example.org"], "index.html").is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let state = all.trust_state(&all.ben, VIEW, 1);
    assert_eq!(state["kind"], json!("view"), "{state}");
    assert_eq!(state["may_reach"], json!(["https://cdn.example.org"]), "{state}");
    assert_eq!(state["reads"]["beds"]["fields"], json!(["title", "Variety", "Row"]), "{state}");
    assert_eq!(state["made_by"], json!("agents/sorter"), "{state}");
    let address = all.frame(&all.ben, VIEW, 1);
    let ticket = address.strip_prefix("/frame/").unwrap();
    // The address of the frame document still needs a login.
    assert!(!all.server.ask("GET", &address, &[], b"").text().contains("window.built"));
    let framed = all.get_frame(&all.ben, &address).is(200);
    let open = policy(&framed);
    assert!(open.starts_with("sandbox allow-scripts;"), "{open}");
    assert!(!open.contains("allow-same-origin"), "{open}");
    assert!(open.contains("connect-src 'self' https://cdn.example.org"), "{open}");
    assert!(framed.header("set-cookie").is_none());
    assert!(framed.text().contains(&format!("<base href=\"/frame/{ticket}/file/\">")), "{}", framed.text());
    // Scripts and styles of the trusted version are served to its frame without a login.
    let script = all.bridge(&format!("/frame/{ticket}/file/app.js")).is(200);
    assert_eq!(script.text(), "window.map = true;");
    assert_eq!(script.header("access-control-allow-origin"), Some("*"));
    assert_eq!(all.bridge(&format!("/frame/{ticket}/file/index.html")).status, 404);
    // A trusted script that asks Factkeep by itself gets what somebody without a login gets.
    all.server.ask("GET", "/v1/me", &[], b"").refused(401, "no_key");
    all.server.ask("GET", "/api/home", &[], b"").refused(401, "no_key");
    // Only reads named in view.toml, with the rights of whoever opened the frame.
    let read = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200).json();
    assert_eq!(read["name"], json!("beds"), "{read}");
    assert_eq!(read["fields"].as_array().unwrap().len(), 3, "{read}");
    let rows = read["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{read}");
    let text = read.to_string();
    assert!(text.contains("north") && text.contains("kale") && text.contains("south"), "{text}");
    let token = read["token"].as_str().unwrap().to_owned();
    let secret = all.bridge(&format!("/frame/{ticket}/bridge/read?name=secret"));
    let missing = all.bridge(&format!("/frame/{ticket}/bridge/read?name=nothing"));
    secret.refused(404, "not_found");
    missing.refused(404, "not_found");
    assert_eq!(secret.text(), missing.text(), "a name that is not there sounds the same");
    // on gives a token, and the same token says nothing changed.
    let first = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds")).is(200).json();
    assert_eq!((&first["name"], &first["changed"]), (&json!("beds"), &json!(true)));
    assert_eq!(first["token"], json!(token));
    let same = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).is(200).json();
    assert_eq!(same["changed"], json!(false), "{same}");
    let next = format!("---\nrow: north\nvariety: chard\n---\n\nA bed, changed.\n");
    act(
        &all.server,
        &all.ana,
        "page.save",
        &json!({"key": "beds/north", "saw": 1, "title": "north", "text": next}),
    )
    .is(200);
    let changed = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).is(200).json();
    assert_eq!(changed["changed"], json!(true), "{changed}");
    assert_ne!(changed["token"], json!(token));
    // Trust taken back stops a frame that is still open.
    all.trust(&all.ana, VIEW, 1, "everybody", false).is(200);
    let stopped = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}"));
    stopped.refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/file/app.js")).refused(403, "stopped");
    let closed = all.get_frame(&all.ben, &address).is(200);
    assert!(policy(&closed).starts_with("sandbox; default-src 'none'"));
}

/// Scenario: trusted-html: It can send
/// Scenario: trusted-html: It can send anywhere
/// Scenario: trusted-html: An address that is not named
#[test]
fn a_version_names_what_it_may_reach() {
    let all = World::new();
    all.save_view(&["https://cdn.example.org"], "index.html").is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let address = all.frame(&all.ben, VIEW, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    let open = policy(&framed);
    assert!(open.contains("https://cdn.example.org"), "{open}");
    assert!(!open.contains("https://evil.example.org"), "{open}");
    assert!(!open.contains("allow-same-origin") && !open.contains("allow-popups"), "{open}");
    // "anywhere" is allowed, and is told as such to the question.
    let all = World::new();
    all.save_view(&["anywhere"], "index.html").is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let state = all.trust_state(&all.ben, VIEW, 1);
    assert_eq!(state["may_reach"], json!(["anywhere"]), "{state}");
    let address = all.frame(&all.ben, VIEW, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    assert!(policy(&framed).contains("connect-src 'self' *"), "{}", framed.text());
}

/// A view in HTML shows each read as a table too, also before anybody trusted its scripts.
#[test]
fn a_view_in_html_shows_its_reads_as_a_table() {
    let all = World::new();
    all.save_view(&["https://cdn.example.org"], "index.html").is(200);
    let asked = all.server.post(&all.ben, "/v1/ask/view", &json!({"view": VIEW})).is(200).json();
    let show = asked["show"].as_array().unwrap_or_else(|| panic!("no looks: {asked}"));
    assert!(
        show.iter().any(|one| one["look"] == json!("html") && one["file"] == json!("index.html")),
        "{asked}"
    );
    assert!(show.iter().all(|one| one["look"] != json!("table")), "{asked}");
    let tables = asked["tables"].as_array().unwrap_or_else(|| panic!("no tables: {asked}"));
    assert_eq!(tables.len(), 1, "{asked}");
    assert_eq!(tables[0]["look"], json!("table"), "{asked}");
    assert_eq!(tables[0]["label"], json!("beds"), "{asked}");
    assert_eq!(tables[0]["columns"].as_array().unwrap().len(), 3, "{asked}");
    assert_eq!(tables[0]["rows"].as_array().unwrap().len(), 2, "{asked}");
    let text = tables[0].to_string();
    assert!(text.contains("north") && text.contains("kale") && text.contains("south"), "{text}");
    // Its rows come with the rights of whoever looks, like every other read.
    let guest = all.server.post(&all.guest, "/v1/ask/view", &json!({"view": VIEW})).is(200).json();
    assert_eq!(guest["tables"], asked["tables"], "{guest}");
}

/// A trusted frame gets the client script that its scripts call; a closed frame does not.
#[test]
fn a_trusted_frame_loads_the_frame_client() {
    let all = World::new();
    all.save_view(&["https://cdn.example.org"], "index.html").is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let address = all.frame(&all.ben, VIEW, 1);
    let framed = all.get_frame(&all.ben, &address).is(200);
    assert!(framed.text().contains("<script src=\"/built/frame-client"), "{}", framed.text());
    // A frame whose scripts are off does not get it, and so nothing can call the bridge.
    let closed = World::new();
    let address = closed.frame(&closed.ben, PAGE, 1);
    let framed = closed.get_frame(&closed.ben, &address).is(200);
    assert!(!framed.text().contains("frame-client"), "{}", framed.text());
}

/// Whoever runs the server can switch scripts off for one space or for all.
#[test]
fn the_server_can_switch_scripts_off() {
    let folder = Folder::new();
    let acme = folder.key("acme", "people/ana", "approve").1;
    let beta = folder.key("beta", "people/bo", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    {
        let server = Server::start(&folder.path, &["--no-scripts-in", "acme"]);
        let push = |server: &Server, who: &str, key: &str| {
            let artifact = json!({"_artifact": {"title": key, "body": {"html": SCRIPT_PAGE}}});
            server
                .post(who, "/v1/team/push", &json!({"artifacts": [{"key": key, "artifact": artifact}]}))
                .is(200);
        };
        push(&server, &agent, "pages/acme");
        // A page in beta, made by a key of beta.
        let beta_agent = folder.key("beta", "agents/writer", "work").1;
        push(&server, &beta_agent, "pages/beta");
        act(
            &server,
            &acme,
            "trust.set",
            &json!({"key": "pages/acme", "version": 1, "for": "everybody", "trusted": true}),
        )
        .is(200);
        act(
            &server,
            &beta,
            "trust.set",
            &json!({"key": "pages/beta", "version": 1, "for": "everybody", "trusted": true}),
        )
        .is(200);
        let state =
            server.with(&acme, "GET", "/v1/trust/script?key=pages/acme&version=1", b"").is(200).json();
        assert_eq!((&state["scripts_off"], &state["runs"]), (&json!(true), &json!(false)), "{state}");
        let beta_state =
            server.with(&beta, "GET", "/v1/trust/script?key=pages/beta&version=1", b"").is(200).json();
        assert_eq!(
            (&beta_state["scripts_off"], &beta_state["runs"]),
            (&json!(false), &json!(true)),
            "{beta_state}"
        );
    }
    let server = Server::start(&folder.path, &["--no-scripts"]);
    let beta_state =
        server.with(&beta, "GET", "/v1/trust/script?key=pages/beta&version=1", b"").is(200).json();
    assert_eq!(
        (&beta_state["scripts_off"], &beta_state["runs"]),
        (&json!(true), &json!(false)),
        "{beta_state}"
    );
}
