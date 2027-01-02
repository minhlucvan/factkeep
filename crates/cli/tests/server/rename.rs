//! Renaming the space and the person at the keyboard: the names that people see, not the keys or the history.

use serde_json::json;

use crate::actions::act;
use crate::client::{Folder, Server, said};
use crate::people::sign_in;
use crate::reads::look;
use crate::spaces::Space;

/// Makes a key in the space that a link made, as the owner's terminal does.
fn key_in(space: &Space, name: &str, role: &str) -> String {
    let folder = space.temp.path().join("team");
    let address = space.place.trim_start_matches("/s/");
    said(&[
        "server",
        "key",
        "add",
        "--workspace",
        address,
        "--name",
        name,
        "--role",
        role,
        "--dir",
        folder.to_str().unwrap(),
    ])
    .trim()
    .to_owned()
}

/// The name that `/v1/me` gives for a key.
fn name_of(server: &Server, key: &str) -> String {
    server.with(key, "GET", "/v1/me", b"").is(200).json()["name"].as_str().unwrap().to_owned()
}

/// Scenario: server: The space is renamed
/// Scenario: server: Someone who may not manage renames no space
#[test]
fn the_space_is_renamed_by_who_may_manage() {
    let room = Space::start();
    let server = &room.server;
    assert_eq!(server.with(&room.key, "GET", "/v1/me", b"").is(200).json()["title"], "Seeds");
    let reader = key_in(&room, "people/guest", "read");
    let worker = key_in(&room, "people/tom", "work");
    let agent = key_in(&room, "agents/writer", "work");

    // A title that fits is trimmed, and everyone in the space sees it.
    act(server, &room.key, "space.rename", &json!({"name": "  Larkmoor Seeds  "})).is(200);
    assert_eq!(server.with(&room.key, "GET", "/v1/me", b"").is(200).json()["title"], "Larkmoor Seeds");
    assert_eq!(server.with(&reader, "GET", "/v1/me", b"").is(200).json()["title"], "Larkmoor Seeds");
    let spaces = look(server, &room.key, "spaces").is(200).json();
    assert_eq!(spaces["spaces"][0]["name"], "Larkmoor Seeds");

    // Who may not manage renames nothing, and the title stays.
    for key in [&reader, &worker, &agent] {
        act(server, key, "space.rename", &json!({"name": "Mine"})).refused(403, "forbidden");
    }
    assert_eq!(server.with(&room.key, "GET", "/v1/me", b"").is(200).json()["title"], "Larkmoor Seeds");

    // A title that the first space would not take is refused in the same words.
    for bad in [" ", " - ", "---", "Lark\nmoor", &"a".repeat(61)] {
        let refused = act(server, &room.key, "space.rename", &json!({"name": bad}));
        refused.refused(400, "invalid");
        assert!(refused.text().contains("Give the space a name"), "{bad:?}: {}", refused.text());
    }
    assert_eq!(server.with(&room.key, "GET", "/v1/me", b"").is(200).json()["title"], "Larkmoor Seeds");
    // The longest title that fits is taken as it is written.
    let long = "a".repeat(60);
    act(server, &room.key, "space.rename", &json!({"name": long})).is(200);
    assert_eq!(server.with(&room.key, "GET", "/v1/me", b"").is(200).json()["title"], long);
}

/// Scenario: server: The space is renamed
#[test]
fn a_workspace_made_by_hand_gets_a_title_too() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    // A workspace of the command line is called what its folder is called.
    assert_eq!(server.with(&ana, "GET", "/v1/me", b"").is(200).json()["title"], "acme");
    act(&server, &ana, "space.rename", &json!({"name": "Larkmoor"})).is(200);
    assert_eq!(server.with(&ana, "GET", "/v1/me", b"").is(200).json()["title"], "Larkmoor");
    let spaces = look(&server, &ana, "spaces").is(200).json();
    assert_eq!(spaces["spaces"][0]["name"], "Larkmoor");
}

/// Scenario: server: A person renames themselves
#[test]
fn a_person_renames_themselves() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    // A second key of the same person, a reader and a person of another space.
    let ana_work = folder.key("acme", "people/ana", "work").1;
    let ben = folder.key("acme", "people/ben", "read").1;
    let server = folder.serve();
    // A computer login and an agent of this person.
    let writer =
        server.post(&ana, "/v1/login/agent", &json!({"as": "agents/writer"})).is(200).json()["secret"]
            .as_str()
            .unwrap()
            .to_owned();
    let desk = act(&server, &ana, "login.computer", &json!({"computer": "Desk"})).is(200).json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = server.with(&ana, "GET", "/v1/me", b"").is(200).json();

    // A typed name becomes a key with the same rule as the first person: Zoë Đặng is people/zoe-dang.
    act(&server, &ana, "person.rename", &json!({"name": "Zoë Đặng"})).is(200);

    // The key keeps its id and has the new name.
    let me = server.with(&ana, "GET", "/v1/me", b"").is(200).json();
    assert_eq!(
        (&me["name"], &me["key"], &me["workspace"], &me["role"]),
        (&json!("people/zoe-dang"), &before["key"], &json!("acme"), &json!("manage")),
    );
    // Every key of the person in the workspace has the new name, and the old key still works.
    assert_eq!(name_of(&server, &ana_work), "people/zoe-dang");
    // The computer login and the agent keep working, and name the new name where the person is meant.
    let computer = server.with(&desk, "GET", "/v1/me", b"").is(200).json();
    assert_eq!(
        (&computer["name"], &computer["owner"]),
        (&json!("people/zoe-dang"), &json!("people/zoe-dang")),
    );
    let agent = server.with(&writer, "GET", "/v1/me", b"").is(200).json();
    assert_eq!((&agent["name"], &agent["owner"]), (&json!("agents/writer"), &json!("people/zoe-dang")),);
    // /v1/spaces, the members list, the agents' owner and the logins show the new name.
    let spaces = look(&server, &ana, "spaces").is(200).json();
    assert_eq!(spaces["spaces"][0]["you"], "people/zoe-dang");
    let members = server.post(&ben, "/v1/members", &json!({})).is(200).json();
    let names: Vec<_> =
        members["members"].as_array().unwrap().iter().map(|one| one["name"].clone()).collect();
    assert_eq!(names, [json!("agents/writer"), json!("people/ben"), json!("people/zoe-dang")]);
    let by_owner = |all: &serde_json::Value| {
        let found = all["agents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["agent"] == "agents/writer" || one["key"] == "agents/writer");
        found.unwrap_or_else(|| panic!("no writer: {all}"))["owner"].clone()
    };
    let told = look(&server, &ben, "agents").is(200).json();
    assert_eq!(by_owner(&told), "people/zoe-dang", "{told}");
    let cookie = sign_in(&server, &ben);
    let at_work = server.ask("GET", "/api/agents", &[("Cookie", cookie.as_str())], b"");
    if at_work.status == 200 {
        assert_eq!(by_owner(&at_work.json()), "people/zoe-dang", "{}", at_work.text());
    }
    let logins = look(&server, &ana, "logins").is(200).json();
    let computered: Vec<_> =
        logins["logins"].as_array().unwrap().iter().map(|one| one["name"].clone()).collect();
    assert!(computered.iter().any(|name| name == "people/zoe-dang"), "{logins}");
    assert!(!logins.to_string().contains("people/ana"), "{logins}");

    // A person who may only read changes their own name too.
    act(&server, &ben, "person.rename", &json!({"name": "Ben Okoye"})).is(200);
    assert_eq!(name_of(&server, &ben), "people/ben-okoye");
}

/// Scenario: server: Only the person changes their own name
#[test]
fn only_the_person_changes_their_own_name() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let hand = folder.key("acme", "agents/reader", "work").1;
    let server = folder.serve();
    let writer =
        server.post(&ana, "/v1/login/agent", &json!({"as": "agents/writer"})).is(200).json()["secret"]
            .as_str()
            .unwrap()
            .to_owned();
    let desk = act(&server, &ana, "login.computer", &json!({"computer": "Desk"})).is(200).json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    // An agent, the login of a computer and an agent made by hand change no person's name.
    for key in [&writer, &desk, &hand] {
        let refused = act(&server, key, "person.rename", &json!({"name": "Nope"}));
        refused.refused(403, "forbidden");
        assert!(
            refused.text().contains("own key") || refused.text().contains("person"),
            "{}",
            refused.text()
        );
    }
    assert_eq!(name_of(&server, &ana), "people/ana");
    let members = server.post(&ana, "/v1/members", &json!({})).is(200).json();
    assert!(members.to_string().contains("people/ana") && !members.to_string().contains("people/nope"));
}

/// Scenario: server: A name that is already taken is refused
#[test]
fn a_taken_name_is_refused() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    folder.key("acme", "people/ben", "read");
    let (cy_id, _cy) = folder.key("acme", "people/cy", "work");
    said(&["server", "key", "end", &cy_id, "--dir", folder.text()]);
    // The same name in another workspace is not taken here.
    folder.key("beta", "people/bo", "manage");
    let server = folder.serve();
    let before = server.post(&ana, "/v1/members", &json!({})).is(200).json();
    // A name of another person here, with accents that make the same key, and of a key that ended.
    for name in ["Ben", "Bén", "Cy"] {
        let refused = act(&server, &ana, "person.rename", &json!({"name": name}));
        refused.refused(409, "taken");
        assert!(refused.text().contains("people/"), "{name}: {}", refused.text());
        assert_eq!(name_of(&server, &ana), "people/ana", "{name}");
    }
    assert_eq!(server.post(&ana, "/v1/members", &json!({})).is(200).json(), before, "nothing changed");
    // Only another workspace has `people/bo`, so it is free here.
    act(&server, &ana, "person.rename", &json!({"name": "Bo"})).is(200);
    assert_eq!(name_of(&server, &ana), "people/bo");
    // The same name once more changes nothing and is no refusal.
    act(&server, &ana, "person.rename", &json!({"name": "Bo"})).is(200);
    assert_eq!(name_of(&server, &ana), "people/bo");
}

/// Scenario: server: A name that does not fit is refused
#[test]
fn a_name_that_does_not_fit_is_refused() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    for bad in ["", " - ", "李小龍", "!!!", &"a".repeat(61)] {
        let refused = act(&server, &ana, "person.rename", &json!({"name": bad}));
        refused.refused(400, "invalid");
        assert!(
            refused.text().contains("a to z") && refused.text().contains("60"),
            "{bad:?}: {}",
            refused.text()
        );
    }
    assert_eq!(name_of(&server, &ana), "people/ana");
    // Sixty letters fit, and become the key of the same rule.
    let long = "a".repeat(60);
    act(&server, &ana, "person.rename", &json!({"name": long})).is(200);
    assert_eq!(name_of(&server, &ana), format!("people/{long}"));
}

/// Scenario: server: A rename keeps what the person had
/// Scenario: server: A rename keeps the old author in history
#[test]
fn a_rename_keeps_what_the_person_had() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let stock = folder.key("acme", "agents/stock", "work").1;
    let server = folder.serve();
    let page = |text: &str| json!({"_artifact": {"title": "The launch", "body": {"markdown": text}}});
    // An approved page that an agent changed waits for her yes.
    server.write(&ana, "shop/launch", &page("We have 42 shops."), "proposed").is(200);
    act(&server, &ana, "page.decide", &json!({"key": "shop/launch", "saw": 1, "act": "approve"})).is(200);
    act(&server, &stock, "page.save", &json!({"key": "shop/launch", "saw": 1, "text": "We have 40 shops."}))
        .is(200);
    // A page of her own, kept at hand.
    act(&server, &ana, "page.save", &json!({"key": "notes/tea", "text": "Tea"})).is(200);
    act(&server, &ana, "favourite.keep", &json!({"key": "notes/tea", "keep": true})).is(200);
    // Something that waits, put aside until a day.
    act(&server, &ana, "today.later", &json!({"key": "shop/launch", "version": 2, "until": "2999-01-04"}))
        .is(200);
    act(&server, &ana, "person.rename", &json!({"name": "Ana Lee"})).is(200);

    // What she kept at hand and put aside is still hers.
    let favourites = look(&server, &ana, "favourites").is(200).json();
    let kept: Vec<_> =
        favourites["favourites"].as_array().unwrap().iter().map(|one| one["key"].clone()).collect();
    assert_eq!(kept, [json!("notes/tea")], "{favourites}");
    let today = look(&server, &ana, "today").is(200).json();
    assert_eq!(
        (&today["aside_total"], &today["aside"][0]["key"]),
        (&json!(1), &json!("shop/launch")),
        "{today}"
    );
    // History keeps the name that stood on what she wrote before.
    let versions = look(&server, &ana, "page/versions?key=notes/tea").is(200).json();
    assert_eq!(versions["versions"][0]["by"]["person"], "people/ana", "{versions}");
}

/// Scenario: server: The old key and session go on after a rename
#[test]
fn the_old_key_and_session_go_on_after_a_rename() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &ana);
    let before = server.with(&ana, "GET", "/v1/me", b"").is(200).json();
    act(&server, &ana, "person.rename", &json!({"name": "Ana Lee"})).is(200);
    // The key that was handed out before still works, with the same id.
    let me = server.with(&ana, "GET", "/v1/me", b"").is(200).json();
    assert_eq!(
        (&me["name"], &me["key"], &me["workspace"]),
        (&json!("people/ana-lee"), &before["key"], &json!("acme")),
    );
    // The browser that was signed in before is still signed in.
    let browser = server.ask("GET", "/v1/me", &[("Cookie", cookie.as_str())], b"").is(200).json();
    assert_eq!((&browser["name"], &browser["key"]), (&json!("people/ana-lee"), &before["key"]),);
    // It still reads and writes under the new name.
    assert_eq!(look(&server, &ana, "today").is(200).status, 200);
    act(&server, &ana, "page.save", &json!({"key": "notes/tea", "text": "Tea"})).is(200);
}
