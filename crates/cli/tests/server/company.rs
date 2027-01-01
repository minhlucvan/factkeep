//! What a new space starts with in its handbook, and that these pages are ordinary pages.

use serde_json::{Value, json};

use crate::client::{Folder, Server};
use crate::spaces::Space;
use crate::starting::{approve, begun};

/// The starter pages of a new space, by key and title.
const STARTERS: [(&str, &str); 3] = [
    ("handbook/about", "About the company"),
    ("handbook/how-we-work", "How we work here"),
    ("handbook/offer", "Products and services"),
];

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

/// The pairs of key and title of the starter pages.
fn starters() -> Vec<(String, String)> {
    STARTERS.iter().map(|(key, title)| ((*key).to_owned(), (*title).to_owned())).collect()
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

/// Only a space made with a person gets starter pages: a bare workspace and an existing space keep their pages.
#[test]
fn a_bare_workspace_and_an_existing_space_keep_their_pages() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    // `factkeep server workspace add` made acme without a person: it has no handbook.
    assert!(listed(&server, &ana).is_empty());
    assert_eq!(server.with(&ana, "GET", "/v1/page?key=handbook/about", b"").status, 404);
    // A space made beside it gets the starter pages.
    let made = server.post(&ana, "/v1/spaces", &json!({"name": "New"})).is(200).json();
    let newer = made["secret"].as_str().unwrap().to_owned();
    let shown: Vec<_> = listed(&server, &newer).into_iter().map(|(key, title, _)| (key, title)).collect();
    assert_eq!(shown, starters());
    // Opening the server again adds none to the existing workspace and none to the space that had them.
    drop(server);
    let server = folder.serve();
    assert!(listed(&server, &ana).is_empty(), "an existing space gets no starter pages");
    let shown: Vec<_> = listed(&server, &newer).into_iter().map(|(key, title, _)| (key, title)).collect();
    assert_eq!(shown, starters());
}
