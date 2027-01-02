//! One click from the desktop app's side: the window session gives this computer a login, the built-in runner is
//! prepared with the bundled `factkeep` and no question, and the fixed request is taken once and reported done.
//! The stand-ins of `set_up` keep npm, Node.js and launchctl away from the real Mac.

use std::fs;
use std::process::Stdio;

use serde_json::{Value, json};

use super::client::{Answer, contains, everything};
use super::commands::err;
use super::launch::PROVIDER_KEY;
use super::people::sign_in;
use super::set_up::Mac;
use super::spaces::Space;

const ADMIN: &str = "agents/admin";
/// The DeepSeek key that the page saves in Vault before the click. It must never land on the Mac or in runner.toml.
const SAVED_KEY: &str = "invented-deepseek-key-saved-in-vault-for-the-click";

/// GET /v1/agent/setup for one agent.
fn setup(space: &Space, agent: &str) -> Value {
    space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={agent}")).is(200).json()
}

/// One action as the window's browser: its cookie, and the origin that an action needs.
fn page(space: &Space, cookie: &str, path: &str, body: &Value) -> Answer {
    let origin = format!("http://{}", space.server.address);
    space.server.ask(
        "POST",
        &format!("{}{path}", space.place),
        &[("Cookie", cookie), ("Origin", &origin), ("Content-Type", "application/json")],
        body.to_string().as_bytes(),
    )
}

/// What the desktop app's own watch reads: the fixed requests for its space.
fn next(space: &Space, cookie: &str) -> Value {
    space
        .server
        .ask("GET", &format!("{}/v1/desktop/next", space.place), &[("Cookie", cookie)], b"")
        .is(200)
        .json()
}

/// The error that the CLI printed as JSON: the last line of standard error, after what it said.
fn failure(out: &std::process::Output) -> Value {
    let shown = String::from_utf8_lossy(&out.stderr);
    let last = shown.lines().rev().find(|line| line.starts_with('{')).unwrap_or_default();
    serde_json::from_str(last).unwrap_or_else(|why| panic!("no error in {shown}: {why}"))
}

/// Scenario: built-in-agents: One click, no questions
/// Scenario: desktop-app: Start on the desktop
#[test]
fn one_click_start_from_the_window_session() {
    let mac = Mac::fresh("");
    let space = &mac.space;
    let cookie = sign_in(&space.server, &space.key);
    // The desktop's own watch: it is there, and nothing waits.
    assert_eq!(next(space, &cookie), json!({"requests": []}));
    assert_eq!(setup(space, ADMIN)["desktop"], json!(true), "the app is there now");
    // The page saved the DeepSeek key in Vault before the click; the model is the space's default, DeepSeek · deepseek-flash.
    page(
        space,
        &cookie,
        "/v1/do/vault.add",
        &json!({"kind": "model", "recipe": "deepseek", "value": SAVED_KEY}),
    )
    .is(200);

    // The page's yes and its click, both from the window's browser session.
    let before = setup(space, ADMIN);
    page(space, &cookie, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": before["version"]})).is(200);
    let started = page(space, &cookie, "/v1/do/agent.start", &json!({"agent": ADMIN})).is(200).json();
    assert_eq!((&started["desktop"], &started["queued"]), (&json!(true), &json!(true)), "{started}");
    let id = started["request"]["id"].as_str().unwrap().to_owned();

    // The desktop takes the one fixed request, and a second look finds nothing.
    let got = next(space, &cookie);
    let requests = got["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 1, "{got}");
    let ask = requests[0].clone();
    assert_eq!(
        (&ask["id"], &ask["kind"], &ask["agent"]),
        (&json!(id), &json!("runner-start"), &json!(ADMIN))
    );
    assert!(ask.get("program").is_none() && ask.get("prompt").is_none(), "{ask}");
    assert_eq!(next(space, &cookie), json!({"requests": []}), "one request is taken once");
    assert_eq!(setup(space, ADMIN)["start"], json!({"state": "preparing"}));

    // The app gets a login of this computer with its window session: a login of its own, never a person's key.
    let minted =
        page(space, &cookie, "/v1/do/login.computer", &json!({"computer": "This Mac"})).is(200).json();
    let login = minted["secret"].as_str().unwrap().to_owned();
    assert!(login.starts_with("fk_") && login != space.key, "not a login of this computer: {minted}");

    // The bundled CLI prepares the runner with no terminal and no question. This Mac never logged in before.
    let out = mac
        .someone
        .command(&mac.someone.work, &["runner", "setup", ADMIN, &mac.address(), "--click", "--json"])
        .env("FACTKEEP_KEY", &login)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", err(&out));
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        (&said["ready"], &said["tokens_per_day"], &said["agent"], &said["route"]),
        (&json!(true), &json!(5_000_000), &json!(ADMIN), &json!("default")),
        "{said}"
    );
    let shown = String::from_utf8_lossy(&out.stderr);
    for asked in ["yes or no", "/start", "Your key of DeepSeek", "Download it?", "How many tokens"] {
        assert!(!shown.contains(asked), "it asked `{asked}`: {shown}");
    }
    assert!(
        !shown.contains(&login)
            && !shown.contains(&space.key)
            && !shown.contains(PROVIDER_KEY)
            && !shown.contains(SAVED_KEY)
    );

    // It reports the request done over the window session. The page then sees a ready Mac and no start in flight.
    page(space, &cookie, "/v1/do/desktop.done", &json!({"id": id, "ok": true})).is(200);
    let after = setup(space, ADMIN);
    assert_eq!((&after["start"], &after["desktop"]), (&json!(null), &json!(true)), "{after}");
    assert_eq!(
        (&after["uses"]["tokens_per_day"], &after["runs"]),
        (&json!(5_000_000), &json!(true)),
        "{after}"
    );

    // The runner is prepared as the click says: the default limit, no provider key on the Mac, the harness, the walls.
    let settings = fs::read_to_string(mac.settings()).unwrap();
    for kept in ["tokens_per_day = 5000000", "harness = \"plugins/dsh\"", "sha256"] {
        assert!(settings.contains(kept), "`{kept}` is missing: {settings}");
    }
    for gone in ["DEEPSEEK_KEY", "model =", "model_at", "key =", "env ="] {
        assert!(!settings.contains(gone), "`{gone}` stayed in runner.toml: {settings}");
    }
    let calls = mac.calls();
    for part in
        ["npm ci --ignore-scripts", "--registry=https://registry.npmjs.org/", "launchctl bootstrap gui/"]
    {
        assert!(calls.contains(part), "no `{part}`: {calls}");
    }
    let starts = fs::read_to_string(mac.starts()).unwrap();
    for part in ["<key>RunAtLoad</key>", "<string>agents/admin</string>", &mac.address()] {
        assert!(starts.contains(part), "no `{part}`: {starts}");
    }
    // Neither the provider key nor the person's own key is on this Mac, in the server's folder or in the stand-ins.
    let person = &space.key;
    for (file, bytes) in
        [everything(&mac.someone.home), everything(mac.space.temp.path()), everything(mac.tools.path())]
            .concat()
    {
        assert!(!contains(&bytes, PROVIDER_KEY) && !contains(&bytes, SAVED_KEY), "{}", file.display());
        assert!(!contains(&bytes, person), "the person's key is on the Mac: {}", file.display());
    }
    // A done for an id that is no more is ignored, and the page still says what stands.
    page(space, &cookie, "/v1/do/desktop.done", &json!({"id": id, "ok": true})).refused(404, "not_found");
}

/// Scenario: desktop-app: The app cannot prepare it
#[test]
fn a_click_with_no_key_in_vault_reports_the_plain_sentence() {
    let mac = Mac::fresh("");
    let space = &mac.space;
    let cookie = sign_in(&space.server, &space.key);
    assert_eq!(next(space, &cookie), json!({"requests": []}));
    let before = setup(space, ADMIN);
    page(space, &cookie, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": before["version"]})).is(200);
    let started = page(space, &cookie, "/v1/do/agent.start", &json!({"agent": ADMIN})).is(200).json();
    let id = started["request"]["id"].as_str().unwrap().to_owned();
    assert_eq!(next(space, &cookie)["requests"].as_array().unwrap().len(), 1);
    let minted =
        page(space, &cookie, "/v1/do/login.computer", &json!({"computer": "This Mac"})).is(200).json();
    let login = minted["secret"].as_str().unwrap();

    // The vault has no key of DeepSeek: the CLI asks nothing and says plainly what is missing.
    let out = mac
        .someone
        .command(&mac.someone.work, &["runner", "setup", ADMIN, &mac.address(), "--click", "--json"])
        .env("FACTKEEP_KEY", login)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    let failed = failure(&out);
    let says = failed["message"].as_str().unwrap().to_owned();
    for part in ["DeepSeek", "Settings > Access > Vault", "None of the runner was set up"] {
        assert!(says.contains(part), "no `{part}`: {says}");
    }
    let shown = String::from_utf8_lossy(&out.stderr);
    for asked in ["Your key of DeepSeek", "yes or no", "/start"] {
        assert!(!shown.contains(asked), "it asked `{asked}`: {shown}");
    }
    assert_eq!(mac.calls(), "", "it downloaded or started something");
    assert!(!mac.settings().exists() && !mac.starts().exists());

    // The app reports the sentence as it is, and the page remembers it for Start again.
    page(space, &cookie, "/v1/do/desktop.done", &json!({"id": id, "ok": false, "says": says})).is(200);
    let after = setup(space, ADMIN);
    assert_eq!(after["start"], json!({"state": "failed", "says": says}), "{after}");
}

/// Scenario: desktop-app: A server on another computer
#[test]
fn a_space_on_another_server_is_not_prepared_by_this_mac() {
    // This Mac's app watches its own server only.
    let mac = Mac::fresh("");
    let here = &mac.space;
    let cookie = sign_in(&here.server, &here.key);
    assert_eq!(next(here, &cookie), json!({"requests": []}), "the app is here, for its own space");

    // Another server, as on another computer: no app of this Mac watches it.
    let elsewhere = Space::start();
    let before = setup(&elsewhere, ADMIN);
    let done = elsewhere
        .server
        .post(&elsewhere.key, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": before["version"]}))
        .is(200);
    drop(done);
    let refused =
        elsewhere.server.post(&elsewhere.key, "/v1/do/agent.start", &json!({"agent": ADMIN})).is(409).json();
    assert_eq!(&refused["code"], &json!("no_desktop"), "{refused}");
    assert_eq!(setup(&elsewhere, ADMIN)["desktop"], json!(false));
    // Nothing waits on that server, and this Mac prepared nothing for it.
    let its = sign_in(&elsewhere.server, &elsewhere.key);
    assert_eq!(next(&elsewhere, &its), json!({"requests": []}));
    assert_eq!(mac.calls(), "", "a runner was prepared for another server");
    assert!(!mac.settings().exists() && !mac.starts().exists());
}
