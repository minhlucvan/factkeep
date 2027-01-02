//! What a new or blank space starts with: its handbook, a page of the person's own, and the mark that keeps them.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::client::{Folder, Server};
use crate::keys::origin;
use crate::spaces::Space;
use crate::starting::{approve, begun};

/// The starter pages of a new space's handbook, by key and title.
const STARTERS: [(&str, &str); 3] = [
    ("handbook/about", "About the company"),
    ("handbook/how-we-work", "How we work here"),
    ("handbook/offer", "Products and services"),
];

/// The page of the person's own that a new space starts with, by key and title.
const OWN: (&str, &str) = ("start-here", "Start here");

/// The file in a workspace folder that says the starter pages were put into this space (or that it was looked at).
const MARK: &str = "starters";

/// A page opened by a program: its title, its words and how it stands.
fn read(server: &Server, key: &str, page: &str) -> Value {
    server.with(key, "GET", &format!("/v1/page?key={page}"), b"").is(200).json()
}

/// The pages directly below `handbook`, with their titles and the approval that counts.
fn listed(server: &Server, key: &str) -> Vec<(String, String, Value)> {
    let told = server.with(key, "GET", "/v1/pages?in=handbook", b"").is(200).json();
    told["places"]
        .as_array()
        .unwrap_or_else(|| panic!("no list of pages: {told}"))
        .iter()
        .map(|one| {
            (
                one["key"].as_str().unwrap().to_owned(),
                one["page"]["title"].as_str().unwrap().to_owned(),
                one["page"]["checked"].clone(),
            )
        })
        .collect()
}

/// The pages of the person's own at the top of the space, outside the apart places, with their titles and approval.
fn own(server: &Server, key: &str) -> Vec<(String, String, Value)> {
    let told = server.with(key, "GET", "/v1/pages", b"").is(200).json();
    told["places"]
        .as_array()
        .unwrap_or_else(|| panic!("no list of pages: {told}"))
        .iter()
        .filter(|one| {
            let key = one["key"].as_str().unwrap();
            let root = key.split('/').next().unwrap_or(key);
            !["handbook", "policies", "mandates", "types", "views", "skills", "agents"].contains(&root)
        })
        .map(|one| {
            (
                one["key"].as_str().unwrap().to_owned(),
                one["page"]["title"].as_str().unwrap_or("").to_owned(),
                one["page"]["checked"].clone(),
            )
        })
        .collect()
}

/// The pairs of key and title of the handbook starter pages.
fn starters() -> Vec<(String, String)> {
    STARTERS.iter().map(|(key, title)| ((*key).to_owned(), (*title).to_owned())).collect()
}

/// Signs a browser in with this key, as the app does, and gives its cookie.
fn browse(server: &Server, key: &str) -> String {
    let signed =
        server.ask("POST", "/sign-in", &origin(&server.address), format!("key={key}").as_bytes()).is(303);
    signed.header("set-cookie").unwrap().split(';').next().unwrap().to_owned()
}

/// One answer of the app, in the space that this browser is signed in to.
fn app(server: &Server, cookie: &str, path: &str) -> Value {
    server.ask("GET", path, &[("Cookie", cookie)], b"").is(200).json()
}

/// The folder of the space on disk, inside the server folder of the test.
fn workspace_of(space: &Space) -> PathBuf {
    let me = space.server.with(&space.key, "GET", "/v1/me", b"").is(200).json();
    let address = me["workspace"].as_str().unwrap();
    space.temp.path().join("team").join("workspaces").join(address)
}

/// Scenario: company-starters: A new space has starter pages
#[test]
fn a_new_space_has_starter_pages() {
    let (space, _someone) = begun();
    // Besides a space made through /begin, a space made through /v1/spaces is new too.
    let other = space.server.post(&space.key, "/v1/spaces", &json!({"name": "Other"})).is(200).json();
    let other = other["secret"].as_str().unwrap().to_owned();
    for (label, key) in
        [("a space made in the browser", space.key.clone()), ("a space made through /v1/spaces", other)]
    {
        let pages = listed(&space.server, &key);
        let shown: Vec<_> = pages.iter().map(|(key, title, _)| (key.clone(), title.clone())).collect();
        assert_eq!(shown, starters(), "{label}");
        for (page, _, checked) in &pages {
            assert_eq!(
                (&checked["by"], &checked["no_yes"], &checked["look"]),
                (&json!("people/ana"), &json!(false), &json!(false)),
                "{label}: {page}: {checked}"
            );
        }
        // Everybody in the space may read them, also a person who may only read.
        let reader = space
            .server
            .post(&key, "/v1/do/key.add", &json!({"name": "people/bo", "role": "read"}))
            .is(200)
            .json();
        let reader = reader["secret"].as_str().unwrap();
        for (page, title) in STARTERS {
            for who in [key.as_str(), reader] {
                let shown = read(&space.server, who, page);
                assert_eq!(
                    (&shown["text"]["title"], &shown["version"], &shown["newest"]),
                    (&json!(title), &json!(1), &json!(1)),
                    "{label}: {page} as {who}"
                );
                assert_eq!(
                    (&shown["review"]["standing"], &shown["text"]["standing"]),
                    (&json!("approved"), &json!("approved")),
                    "{label}: {page} as {who}"
                );
                assert!(!shown["text"]["markdown"].as_str().unwrap().is_empty(), "{label}: {page}");
            }
        }
    }
}

/// Scenario: company-starters: A starter page asks, and invents nothing
#[test]
fn a_starter_page_asks_and_invents_nothing() {
    let (space, _someone) = begun();
    let topics: [(&str, &[&str]); 3] = [
        (
            "handbook/about",
            &["What we do", "Who we serve", "How we make money", "What must never happen", "What we are not"],
        ),
        ("handbook/how-we-work", &[]),
        ("handbook/offer", &["What we offer", "Who it is for", "What it costs", "What we do not offer"]),
    ];
    for (page, headings) in topics {
        let shown = read(&space.server, &space.key, page);
        let text =
            shown["text"]["markdown"].as_str().unwrap_or_else(|| panic!("no words in {page}: {shown}"));
        assert!(text.contains("## To fill in"), "{page} has no questions to fill in: {text}");
        let asks = text.split_once("## To fill in").unwrap().1;
        assert!(asks.contains('?'), "{page} does not ask what to fill in: {text}");
        assert!(!text.chars().any(|c| c.is_ascii_digit()), "{page} holds a digit: {text}");
        for sign in ["$", "€", "£", "USD", "EUR", "usd", "eur"] {
            assert!(!text.contains(sign), "{page} holds the price sign `{sign}`: {text}");
        }
        for heading in headings {
            assert!(text.contains(heading), "{page} does not ask `{heading}`: {text}");
        }
    }
}

/// Scenario: company-starters: Starter pages are ordinary pages
#[test]
fn starter_pages_are_ordinary_pages() {
    let mut space = Space::start();
    // The person changes About the company as any page.
    let first = read(&space.server, &space.key, "handbook/about");
    let old = first["text"]["markdown"].as_str().unwrap().to_owned();
    let words = "# About the company\n\nWe repair bicycles for the people of our town.\n";
    let push = json!({"artifacts": [{"key": "handbook/about", "saw": 1,
        "artifact": {"_artifact": {"title": "About the company", "body": {"markdown": words}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    let changed = read(&space.server, &space.key, "handbook/about");
    assert_eq!((&changed["version"], &changed["newest"]), (&json!(2), &json!(2)));
    assert_eq!(changed["text"]["markdown"], words);
    approve(&space, "handbook/about", 2).is(200);
    let changed = read(&space.server, &space.key, "handbook/about");
    assert_eq!(
        (&changed["review"]["standing"], &changed["text"]["standing"], &changed["text"]["markdown"]),
        (&json!("approved"), &json!("approved"), &json!(words))
    );
    assert!(!changed["text"]["markdown"].as_str().unwrap().contains("What must never happen"));
    let first =
        space.server.with(&space.key, "GET", "/v1/page?key=handbook/about&version=1", b"").is(200).json();
    assert_eq!(
        (&first["version"], &first["text"]["markdown"]),
        (&json!(1), &json!(old)),
        "the first words stay in the history"
    );

    // The person removes Products and services as any page.
    space.server.post(&space.key, "/v1/do/page.trash", &json!({"key": "handbook/offer", "saw": 1})).is(200);
    let left: Vec<_> = listed(&space.server, &space.key).into_iter().map(|(key, ..)| key).collect();
    assert_eq!(left, ["handbook/about", "handbook/how-we-work"], "the page that was thrown away is gone");
    let trash = space.server.with(&space.key, "GET", "/v1/trash", b"").is(200).json();
    assert!(trash["pages"].as_array().unwrap().iter().any(|one| one["key"] == "handbook/offer"), "{trash}");

    // Opening the server again restores neither the old words nor the page that was thrown away.
    space.server.stop();
    space.server.ended();
    let restarted = Server::start(&space.temp.path().join("team"), &[]);
    let left: Vec<_> = listed(&restarted, &space.key).into_iter().map(|(key, ..)| key).collect();
    assert_eq!(left, ["handbook/about", "handbook/how-we-work"]);
    let about = read(&restarted, &space.key, "handbook/about");
    assert_eq!(
        (&about["text"]["markdown"], &about["review"]["standing"]),
        (&json!(words), &json!("approved"))
    );
    let trash = restarted.with(&space.key, "GET", "/v1/trash", b"").is(200).json();
    assert!(trash["pages"].as_array().unwrap().iter().any(|one| one["key"] == "handbook/offer"), "{trash}");
}

/// Scenario: company-starters: A new space starts with a page of your own
#[test]
fn a_new_space_starts_with_a_page_of_your_own() {
    let (space, _someone) = begun();
    let other = space.server.post(&space.key, "/v1/spaces", &json!({"name": "Other"})).is(200).json();
    let other = other["secret"].as_str().unwrap().to_owned();
    for (label, key) in
        [("a space made in the browser", space.key.clone()), ("a space made through /v1/spaces", other)]
    {
        // Start here stands in the person's own pages, and not in the handbook.
        let pages = own(&space.server, &key);
        assert_eq!(
            pages.iter().map(|(key, title, _)| (key.as_str(), title.as_str())).collect::<Vec<_>>(),
            [(OWN.0, OWN.1)],
            "{label}"
        );
        assert_eq!(
            (&pages[0].2["by"], &pages[0].2["no_yes"], &pages[0].2["look"]),
            (&json!("people/ana"), &json!(false), &json!(false)),
            "{label}: {}",
            pages[0].2
        );
        let handbook: Vec<_> = listed(&space.server, &key).into_iter().map(|(page, ..)| page).collect();
        assert_eq!(handbook, ["handbook/about", "handbook/how-we-work", "handbook/offer"], "{label}");
        // Everybody in the space may read it, also a person who may only read.
        let reader = space
            .server
            .post(&key, "/v1/do/key.add", &json!({"name": "people/bo", "role": "read"}))
            .is(200)
            .json();
        let reader = reader["secret"].as_str().unwrap();
        for who in [key.as_str(), reader] {
            let shown = read(&space.server, who, OWN.0);
            assert_eq!(
                (&shown["text"]["title"], &shown["version"], &shown["newest"]),
                (&json!(OWN.1), &json!(1), &json!(1)),
                "{label}: Start here as {who}"
            );
            assert_eq!(
                (&shown["review"]["standing"], &shown["text"]["standing"]),
                (&json!("approved"), &json!("approved")),
                "{label}: Start here as {who}"
            );
        }
    }
}

/// Scenario: company-starters: The page of your own asks, and invents nothing
#[test]
fn the_page_of_your_own_asks_and_invents_nothing() {
    let (space, _someone) = begun();
    let shown = read(&space.server, &space.key, OWN.0);
    let text =
        shown["text"]["markdown"].as_str().unwrap_or_else(|| panic!("no words in Start here: {shown}"));
    for heading in ["What do you want to write down?", "What happens to it?", "## To fill in"] {
        assert!(text.contains(heading), "Start here has no `{heading}`: {text}");
    }
    let asks = text.split_once("## To fill in").unwrap().1;
    assert!(asks.contains('?'), "Start here does not ask what to fill in: {text}");
    assert!(!text.chars().any(|c| c.is_ascii_digit()), "Start here holds a digit: {text}");
    for sign in ["$", "€", "£", "USD", "EUR", "usd", "eur"] {
        assert!(!text.contains(sign), "Start here holds the price sign `{sign}`: {text}");
    }
}

/// Scenario: company-starters: A blank space gets the starter pages once
/// Scenario: company-starters: A key alone does not fill a blank space
#[test]
fn a_blank_space_gets_the_starter_pages_once() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    // A key alone does not fill the space: the starter pages wait for a person in the app.
    assert!(listed(&server, &ana).is_empty());
    assert!(own(&server, &ana).is_empty());
    // `factkeep server workspace add` made acme with no pages and no mark: the first browser look fills it.
    let cookie = browse(&server, &ana);
    let pages = app(&server, &cookie, "/v1/pages?in=handbook");
    let listed_now = pages["places"].as_array().unwrap_or_else(|| panic!("no list of pages: {pages}"));
    let shown: Vec<_> = listed_now
        .iter()
        .map(|one| {
            (one["key"].as_str().unwrap().to_owned(), one["page"]["title"].as_str().unwrap().to_owned())
        })
        .collect();
    assert_eq!(shown, starters());
    for one in listed_now {
        let checked = &one["page"]["checked"];
        assert_eq!(
            (&checked["by"], &checked["no_yes"], &checked["look"]),
            (&json!("people/ana"), &json!(false), &json!(false)),
            "{one}"
        );
    }
    let pages = own(&server, &ana);
    assert_eq!(
        pages.iter().map(|(key, title, _)| (key.as_str(), title.as_str())).collect::<Vec<_>>(),
        [(OWN.0, OWN.1)]
    );
    let shown = read(&server, &ana, OWN.0);
    assert_eq!(
        (&shown["text"]["title"], &shown["version"], &shown["review"]["standing"]),
        (&json!(OWN.1), &json!(1), &json!("approved"))
    );
    // The built-in admin comes with a space made in the app; a workspace that already exists gets no agent.
    assert_eq!(server.with(&ana, "GET", "/v1/page?key=agents/admin", b"").status, 404);
    // The space is marked, and opening the server again adds no second copy.
    let mark = folder.path.join("workspaces").join("acme").join(MARK);
    assert!(mark.is_file(), "the space is not marked: {}", mark.display());
    drop(server);
    let server = folder.serve();
    // A new browser look finds the space marked, and adds no second copy.
    let cookie = browse(&server, &ana);
    let pages = app(&server, &cookie, "/v1/pages?in=handbook");
    let again: Vec<_> = pages["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (one["key"].as_str().unwrap().to_owned(), one["page"]["title"].as_str().unwrap().to_owned())
        })
        .collect();
    assert_eq!(again, starters());
    let pages = own(&server, &ana);
    assert_eq!(
        pages.iter().map(|(key, title, _)| (key.as_str(), title.as_str())).collect::<Vec<_>>(),
        [(OWN.0, OWN.1)]
    );
    let shown = read(&server, &ana, OWN.0);
    assert_eq!((&shown["version"], &shown["newest"]), (&json!(1), &json!(1)));
}

/// Scenario: company-starters: A space that already has a page of its own gets none
#[test]
fn a_space_that_already_has_a_page_of_its_own_gets_none() {
    let mut space = Space::start();
    // A space from before had a page of its own, and no starter pages it never got.
    let push = json!({"artifacts": [{"key": "prices", "artifact": {"_artifact": {"title": "Prices",
        "body": {"markdown": "# Prices\n\nA bag of seed is five coins.\n"}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    approve(&space, "prices", 1).is(200);
    for (page, saw) in [("handbook/offer", 1), (OWN.0, 1)] {
        space.server.post(&space.key, "/v1/do/page.trash", &json!({"key": page, "saw": saw})).is(200);
    }
    let mark = workspace_of(&space).join(MARK);
    assert!(mark.is_file(), "a space made now is marked: {}", mark.display());
    std::fs::remove_file(&mark).unwrap();
    // Opening it again in the app looks at it once: nothing comes back, because the space has Prices of its own.
    space.server.stop();
    space.server.ended();
    let restarted = Server::start(&space.temp.path().join("team"), &[]);
    let cookie = browse(&restarted, &space.key);
    let _ = app(&restarted, &cookie, "/v1/pages");
    let left: Vec<_> = listed(&restarted, &space.key).into_iter().map(|(key, ..)| key).collect();
    assert_eq!(left, ["handbook/about", "handbook/how-we-work"]);
    let pages = own(&restarted, &space.key);
    assert_eq!(
        pages.iter().map(|(key, title, _)| (key.as_str(), title.as_str())).collect::<Vec<_>>(),
        [("prices", "Prices")],
        "Start here or a Company page came back"
    );
    assert!(mark.is_file(), "the space is marked when it is looked at");
    let prices = read(&restarted, &space.key, "prices");
    assert_eq!(prices["text"]["title"], "Prices");
}

/// Scenario: company-starters: A removed starter page does not come back
#[test]
fn a_removed_starter_page_does_not_come_back() {
    let mut space = Space::start();
    for (page, saw) in [(OWN.0, 1), ("handbook/about", 1)] {
        space.server.post(&space.key, "/v1/do/page.trash", &json!({"key": page, "saw": saw})).is(200);
    }
    space.server.stop();
    space.server.ended();
    let restarted = Server::start(&space.temp.path().join("team"), &[]);
    let left: Vec<_> =
        listed(&restarted, &space.key).into_iter().map(|(key, title, _)| (key, title)).collect();
    assert_eq!(
        left,
        [
            ("handbook/how-we-work".to_owned(), "How we work here".to_owned()),
            ("handbook/offer".to_owned(), "Products and services".to_owned())
        ]
    );
    let pages = own(&restarted, &space.key);
    assert!(pages.is_empty(), "Start here came back: {pages:?}");
    for (page, title) in
        [("handbook/how-we-work", "How we work here"), ("handbook/offer", "Products and services")]
    {
        let shown = read(&restarted, &space.key, page);
        assert_eq!(
            (&shown["text"]["title"], &shown["version"], &shown["review"]["standing"]),
            (&json!(title), &json!(1), &json!("approved")),
            "{page}"
        );
    }
}
