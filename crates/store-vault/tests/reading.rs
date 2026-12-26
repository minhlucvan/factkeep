//! How notes become facts.
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use common::*;

/// Scenario: vault-store: A handwritten note is read
#[test]
fn reads_a_handwritten_note() {
    let repo = Repo::new();
    repo.put(
        "Costs/March.md",
        "---\ntags: [a, b]\nstatus: supported # checked\n---\n\n# Spend in March\n\nWords.\n",
    );
    repo.put("page.md", "# Only a page\n");
    repo.put("todo.md", "---\nstatus: doing\n---\n# A task\n");
    repo.commit_all();
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["costs/march"]);
    let record = get(&store, "costs/march", At::Latest).unwrap();
    let mut fact = Fact::new("Spend in March", Kind::Asserted, Status::Supported);
    fact.text = "\n# Spend in March\n\nWords.\n".into();
    assert_eq!((record.fact, record.version, record.commit), (fact, Version(1), CommitId(1)));
}

/// Scenario: vault-store: A folder uses its own words
#[test]
fn translates_the_words_of_a_folder() {
    let repo = Repo::new();
    repo.put(
        "factkeep.toml",
        "utc_offset = \"+07:00\"\n[status]\nmeasured = \"supported\"\nlore = \"proposed\"\n\
         [kind]\nmeasured = \"observed\"\npaper = \"extracted\"\n\
         [fields]\nevidence = \"source\"\ndue = \"recheck\"\n",
    );
    repo.put(
        "a.md",
        "---\nstatus: measured\nsource: https://example.com/a#b\nrecheck: 2026-12-25\n---\n# A\n",
    );
    repo.put(
        "b.md",
        "---\ntype: paper\nstatus: lore\nsource:\n  - \"[[a]]\"\n  - source: a book\n    quote: 'it''s so'\n---\n# B\n",
    );
    repo.commit_all();
    let store = repo.open();
    let a = get(&store, "a", At::Latest).unwrap().fact;
    assert_eq!((a.kind, a.status), (Kind::Observed, Status::Supported));
    assert_eq!(a.evidence, [Evidence { source: "https://example.com/a#b".into(), quote: None }]);
    assert_eq!(a.due, Some(time("2026-12-25T16:59:59.999Z")));
    let b = get(&store, "b", At::Latest).unwrap().fact;
    assert_eq!((b.kind, b.status), (Kind::Extracted, Status::Proposed));
    assert_eq!(b.evidence[0].source, "[[a]]");
    assert_eq!(b.evidence[1], Evidence { source: "a book".into(), quote: Some("it's so".into()) });

    // The store writes the folder's own words and fields.
    let mut changed = b.clone();
    changed.status = Status::Supported;
    changed.due = Some(time("2027-01-01T00:00:00Z"));
    write(&store, &[("b", changed.clone(), Some(1))]).unwrap();
    assert_eq!(get(&store, "b", At::Latest).unwrap().fact, changed);
    let text = repo.text("b.md");
    assert!(
        text.contains("status: measured\n") && text.contains("recheck: 2027-01-01T00:00:00Z\n"),
        "{text}"
    );
}

/// Scenario: vault-store: The settings have a mistake
#[test]
fn refuses_unknown_settings() {
    for bad in [
        "colour = 1\n",
        "[status]\nmeasured = \"true\"\n",
        "utc_offset = \"7\"\n",
        "[fields]\ntitle = \"x\"\n",
        "[fields]\ndue = \"status\"\n",
        "[fields]\ndue = \"x\"\npublic = \"x\"\n",
    ] {
        let repo = Repo::new();
        repo.put("factkeep.toml", bad);
        let refused = VaultStore::open(&repo.vault, repo.clock.clock()).err().expect(bad).to_string();
        assert!(refused.contains("factkeep.toml"), "{refused}");
    }
}

/// Scenario: vault-store: A field cannot be read
#[test]
fn an_unreadable_field_is_an_error() {
    let repo = Repo::new();
    for (name, line) in [
        ("due", "due: soon"),
        ("public", "public: 2026-02-30"),
        ("kind", "kind: guess"),
        ("rests", "rests_on: [\"x@one\"]"),
        ("evidence", "evidence: [{\"quote\": \"no source\"}]"),
        ("twice", "status: wrong"),
        ("value", "value: [1, 2"),
        ("key", "key: Not A Key"),
        ("indent", "not a field"),
    ] {
        repo.put(&format!("{name}.md"), &format!("---\nstatus: supported\n{line}\n---\n# T\n"));
    }
    repo.commit_all();
    let store = repo.open();
    assert_eq!(names(&store, At::Latest).len(), 9);
    for name in names(&store, At::Latest) {
        let refused = try_get(&store, &name, At::Latest).unwrap_err().to_string();
        assert!(refused.contains(&format!("{name}.md:3")), "{refused}");
    }
}

/// Scenario: vault-store: A name has spaces, accents or quotes
#[test]
fn makes_keys_from_hostile_names() {
    let repo = Repo::new();
    let mut expected = vec![
        ("Chi phí/Đường đi.md", "chi-phi/duong-di"),
        ("a \"quoted\" name.md", "a-quoted-name"),
        ("two\nlines.md", "two-lines"),
        (":(glob)*.md", "glob"),
        ("-dash--.md", "dash"),
        ("Tie\u{302}\u{301}ng Vie\u{323}\u{302}t.md", "tieng-viet"),
        ("v1.2_x.md", "v1.2_x"),
        ("tab\there $(echo no) `no`.md", "tab-here-echo-no-no"),
    ];
    // Windows allows none of these signs in a name.
    expected.retain(|(name, _)| !cfg!(windows) || !name.contains(['"', '\n', '\t', ':', '*']));
    for (name, _) in &expected {
        repo.put(name, "---\nstatus: supported\nvalue: 1\n---\n");
    }
    repo.put(".hidden/x.md", "---\nstatus: supported\n---\n");
    repo.commit_all();
    let store = repo.open();
    let mut keys: Vec<_> = expected.iter().map(|(_, key)| (*key).to_owned()).collect();
    keys.sort();
    assert_eq!(names(&store, At::Latest), keys);
    for (index, (name, key)) in expected.iter().enumerate() {
        write(&store, &[(key, number(index as i64 + 10), Some(1))]).unwrap();
        assert_eq!(get(&store, key, At::Latest).unwrap().fact, number(index as i64 + 10));
        assert_eq!(get(&store, key, At::Commit(CommitId(1))).unwrap().fact.value, 1);
        assert!(repo.text(name).contains(&format!("value: {}", index + 10)));
    }
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

/// Scenario: vault-store: A note names its own key
#[test]
fn a_named_key_survives_a_move() {
    let repo = Repo::new();
    repo.put("old.md", "---\nkey: team/spend\nstatus: supported\nvalue: 1\n---\n");
    repo.commit_all();
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["team/spend"]);
    std::fs::create_dir(repo.vault.join("new")).unwrap();
    std::fs::rename(repo.vault.join("old.md"), repo.vault.join("new/place.md")).unwrap();
    repo.commit_all();
    assert_eq!(versions(&store, "team/spend"), [(1, 1)]);
    write(&store, &[("team/spend", number(2), Some(1))]).unwrap();
    assert!(repo.text("new/place.md").contains("value: 2"));
    assert!(!repo.vault.join("team").exists());
}

/// Scenario: vault-store: Two notes have one key
#[test]
fn never_picks_between_two_notes() {
    let repo = Repo::new();
    repo.put("my cost.md", "---\nstatus: supported\nvalue: 1\n---\n");
    repo.commit_all();
    repo.put("my-cost.md", "---\nstatus: supported\nvalue: 2\n---\n");
    repo.commit_all();
    let store = repo.open();
    let refused = try_get(&store, "my-cost", At::Latest).unwrap_err().to_string();
    assert!(refused.contains("my cost.md") && refused.contains("my-cost.md"), "{refused}");
    assert!(block_on(store.history(&[key("my-cost")], At::Latest)).is_err());
    assert!(write(&store, &[("my-cost", number(3), Some(1))]).is_err());
    assert_eq!(get(&store, "my-cost", At::Commit(CommitId(1))).unwrap().fact.value, 1);

    std::fs::remove_file(repo.vault.join("my cost.md")).unwrap();
    repo.commit_all();
    assert_eq!(get(&store, "my-cost", At::Latest).unwrap().version, Version(2));
}

/// Scenario: vault-store: A linked source changes later
#[test]
fn a_link_keeps_the_version_it_had() {
    let repo = Repo::new();
    let source = |value| format!("---\nstatus: supported\nvalue: {value}\n---\n");
    repo.put("data/Spend.md", &source(1));
    repo.commit_all();
    repo.put("data/Spend.md", &source(2));
    repo.put("pace.md", "---\nstatus: supported\nrests_on:\n  - [[Spend|the spend]]\n---\n# Pace\n");
    repo.commit_all();
    let store = repo.open();
    let named = |version| vec![Dependency { key: key("data/spend"), version: Version(version) }];
    assert_eq!(get(&store, "pace", At::Latest).unwrap().fact.rests_on, named(2));

    repo.put("data/Spend.md", &source(3));
    repo.commit_all();
    assert_eq!(get(&store, "data/spend", At::Latest).unwrap().version, Version(3));
    assert_eq!(get(&store, "pace", At::Latest).unwrap().fact.rests_on, named(2));

    // A tag says nothing about the fact, so it does not count as looking again.
    repo.put(
        "pace.md",
        "---\ntags: [x]\nstatus: supported\nrests_on:\n  - [[Spend|the spend]]\n---\n# Pace\n",
    );
    repo.commit_all();
    let pace = get(&store, "pace", At::Latest).unwrap();
    assert_eq!((pace.version, pace.fact.rests_on), (Version(1), named(2)));

    // An agent looked again and found the same: the new source version is written down.
    let mut again = get(&store, "pace", At::Latest).unwrap().fact;
    again.rests_on = named(3);
    write(&store, &[("pace", again.clone(), Some(1))]).unwrap();
    let pace = get(&store, "pace", At::Latest).unwrap();
    assert_eq!((pace.version, pace.fact), (Version(2), again));
}

/// Changing another field must not make a stale fact look fresh.
#[test]
fn a_write_never_moves_a_link_by_itself() {
    let repo = Repo::new();
    let source = |value| format!("---\nstatus: supported\nvalue: {value}\n---\n");
    repo.put("spend.md", &source(1));
    repo.put("pace.md", "---\nstatus: supported\nrests_on: [\"[[spend]]\"]\n---\n# Pace\n");
    repo.commit_all();
    repo.put("spend.md", &source(2));
    repo.commit_all();
    let store = repo.open();
    let mut doubted = get(&store, "pace", At::Latest).unwrap().fact;
    doubted.status = Status::Disputed;
    write(&store, &[("pace", doubted.clone(), Some(1))]).unwrap();
    assert_eq!(doubted.rests_on[0].version, Version(1));
    assert_eq!(get(&store, "pace", At::Latest).unwrap().fact, doubted);
}

/// Scenario: vault-store: A linked source is not a fact
#[test]
fn a_link_to_no_fact_counts_as_missing() {
    let repo = Repo::new();
    repo.put("Page.md", "# Just words\n");
    repo.put("a.md", "---\nstatus: supported\nrests_on: [\"[[Page]]\", \"[[Nowhere]]\"]\n---\n# A\n");
    repo.commit_all();
    let store = repo.open();
    let mut fact = get(&store, "a", At::Latest).unwrap().fact;
    let missing = |name| Dependency { key: key(name), version: Version(0) };
    assert_eq!(fact.rests_on, [missing("page"), missing("nowhere")]);
    fact.status = Status::Disputed;
    write(&store, &[("a", fact.clone(), Some(1))]).unwrap();
    assert_eq!(get(&store, "a", At::Latest).unwrap().fact, fact);
}

/// A total of 5 that rests on links to a price and a fee, both at version 1. The price is at version 2 now.
fn moved_under_a_note() -> Repo {
    let repo = Repo::new();
    repo.put("price.md", "---\nstatus: supported\nvalue: 3\n---\n");
    repo.put("fee.md", "---\nstatus: supported\nvalue: 2\n---\n");
    repo.put("total.md", TOTAL);
    repo.commit_all();
    repo.put("price.md", "---\nstatus: supported\nvalue: 4\n---\n");
    repo.commit_all();
    repo
}

const TOTAL: &str = "---\nstatus: supported\nvalue: 5\nrests_on:\n  - \"[[price]]\"\n---\nFor a mnth.\n";

fn sources(store: &VaultStore, name: &str) -> Vec<(String, u64)> {
    let links = get(store, name, At::Latest).unwrap().fact.rests_on;
    links.into_iter().map(|link| (link.key.to_string(), link.version.0)).collect()
}

fn price(version: u64) -> (String, u64) {
    ("price".into(), version)
}

/// Scenario: vault-store: Only the wording is corrected
#[test]
fn an_edit_of_the_words_keeps_the_warning() {
    for (old, new) in [
        ("mnth", "month"),
        ("supported", "proposed"),
        ("value: 5", "value: 5\ndue: 2027-01-01"),
        ("value: 5", "value: 5\nevidence: a list"),
        ("  - \"[[price]]\"", "  - \"[[price]]\" # the list price"),
    ] {
        let repo = moved_under_a_note();
        let store = repo.open();
        repo.put("total.md", &TOTAL.replace(old, new));
        assert_eq!(sources(&store, "total"), [price(1)], "{new}, not committed");
        repo.commit_all();
        assert_eq!(sources(&store, "total"), [price(1)], "{new}");
        assert_eq!(sources(&repo.open(), "total"), [price(1)], "{new}, read again");
    }

    let repo = moved_under_a_note();
    repo.put("price.md", "---\nstatus: supported\nvalue: 6\n---\n");
    repo.put("total.md", &TOTAL.replace("mnth", "month"));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(1)], "in one commit with the source");

    let repo = moved_under_a_note();
    let store = repo.open();
    let mut fact = get(&store, "total", At::Latest).unwrap().fact;
    fact.text = "For a month.\n".into();
    write(&store, &[("total", fact, Some(1))]).unwrap();
    assert_eq!(sources(&store, "total"), [price(1)], "with the command");
    assert!(repo.text("total.md").contains("[[price]]"), "the link stays a link");
}

/// Only a break in reading, not a deletion, lies between the two versions.
#[test]
fn a_mistake_in_between_keeps_the_warning() {
    let repo = moved_under_a_note();
    repo.put("total.md", &TOTAL.replace("value: 5", "value: 5\ndue: soon"));
    repo.commit_all();
    repo.put("total.md", &TOTAL.replace("mnth", "month"));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(1)]);

    std::fs::remove_file(repo.vault.join("total.md")).unwrap();
    repo.commit_all();
    repo.put("total.md", TOTAL);
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(2)], "a deleted note starts anew");
}

/// Scenario: vault-store: The value is worked out again
#[test]
fn a_new_value_takes_the_newest_sources() {
    let repo = moved_under_a_note();
    repo.put("total.md", &TOTAL.replace("value: 5", "value: 6"));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(2)]);

    // A title is the value of a note that gives no other.
    let titled = |title: &str| TOTAL.replace("value: 5\n", "").replace("For a mnth.", title);
    let repo = Repo::new();
    repo.put("price.md", "---\nstatus: supported\nvalue: 3\n---\n");
    repo.put("total.md", &titled("# It costs 5"));
    repo.commit_all();
    repo.put("price.md", "---\nstatus: supported\nvalue: 4\n---\n");
    repo.commit_all();
    repo.put("total.md", &titled("# It costs 5\nEach month."));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(1)]);
    repo.put("total.md", &titled("# It costs 6\nEach month."));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(2)]);
}

/// Scenario: vault-store: Someone looked, and the value is still right
#[test]
fn looking_again_is_said_with_a_version() {
    let repo = moved_under_a_note();
    let store = repo.open();
    let mut fact = get(&store, "total", At::Latest).unwrap().fact;
    fact.rests_on[0].version = Version(2);
    write(&store, &[("total", fact, Some(1))]).unwrap();
    assert_eq!(sources(&store, "total"), [price(2)]);
    repo.put("total.md", &repo.text("total.md").replace("mnth", "month"));
    repo.commit_all();
    assert_eq!(sources(&store, "total"), [price(2)]);

    let repo = moved_under_a_note();
    repo.put("total.md", &TOTAL.replace("\"[[price]]\"", "price@2"));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [price(2)]);
}

/// Scenario: vault-store: One more source is linked
#[test]
fn a_new_link_moves_no_other() {
    let repo = moved_under_a_note();
    repo.put("fee.md", "---\nstatus: supported\nvalue: 9\n---\n");
    repo.put(
        "total.md",
        &TOTAL.replace("  - \"[[price]]\"", "  - \"[[fee]]\"\n  - \"[[price]]\"\n  - \"[[late]]\""),
    );
    repo.commit_all();
    let store = repo.open();
    let missing = ("late".to_owned(), 0);
    assert_eq!(sources(&store, "total"), [("fee".to_owned(), 2), price(1), missing]);

    // A link that led to no fact never stood for a version, so it takes the first one there is.
    repo.put("late.md", "---\nstatus: supported\nvalue: 1\n---\n");
    repo.put("total.md", &repo.text("total.md").replace("mnth", "month"));
    repo.commit_all();
    assert_eq!(sources(&store, "total"), [("fee".to_owned(), 2), price(1), ("late".to_owned(), 1)]);
}

/// The words of the link are the same, but the note behind them is another one.
#[test]
fn a_link_that_leads_elsewhere_starts_anew() {
    let repo = moved_under_a_note();
    std::fs::remove_file(repo.vault.join("price.md")).unwrap();
    for value in [7, 8, 9] {
        repo.put("new/price.md", &format!("---\nstatus: supported\nvalue: {value}\n---\n"));
        repo.commit_all();
    }
    repo.put("total.md", &TOTAL.replace("mnth", "month"));
    repo.commit_all();
    assert_eq!(sources(&repo.open(), "total"), [("new/price".to_owned(), 3)]);
}

/// Scenario: store: A stored fact already has a reserved name
#[test]
fn a_folder_that_uses_a_reserved_name_still_works() {
    let repo = Repo::new();
    repo.put("Sys/Notes/A.md", "---\nstatus: supported\n---\n# A note about systems\n");
    repo.put("Sys.md", "---\nstatus: supported\n---\n# All systems\n");
    repo.put("later.md", "---\nstatus: supported\nvalue: {\"_later\": 1}\n---\n# Later\n");
    repo.put("spend.md", "---\nstatus: supported\nvalue: 1\n---\n# Spend\n");
    repo.commit_all();
    let store = repo.open();
    assert_eq!(names(&store, At::Latest), ["later", "spend", "sys", "sys/notes/a"]);
    assert_eq!(get(&store, "sys/notes/a", At::Latest).unwrap().fact.value, "A note about systems");
    let later = get(&store, "later", At::Latest).unwrap().fact;
    assert_eq!(later.value, serde_json::json!({"_later": 1}));
    assert_eq!(versions(&store, "sys/notes/a").len(), 1);

    write(&store, &[("spend", number(2), Some(1))]).unwrap();
    let before = repo.snapshot();
    let mut corrected = later;
    corrected.status = Status::Wrong;
    let refused = write(&store, &[("later", corrected, Some(1))]).unwrap_err();
    assert_eq!(refused, StoreError::ReservedValue { key: key("later"), name: "_later".into() });
    let refused = write(&store, &[("sys/notes/a", number(1), Some(1))]).unwrap_err();
    assert_eq!(refused, StoreError::ReservedKey(key("sys/notes/a")));
    let refused = write(&store, &[("sys", number(1), Some(1))]).unwrap_err();
    assert_eq!(refused, StoreError::ReservedKey(key("sys")));
    assert_eq!(repo.snapshot(), before);
    write(&store, &[("later", number(3), Some(1))]).unwrap();
}

#[test]
fn a_note_that_cannot_be_read_is_named() {
    let repo = Repo::new();
    repo.put("good.md", "---\nstatus: supported\n---\n# T\n");
    repo.put("bad.md", "---\nstatus: supported\nkind: guess\n---\n# T\n");
    repo.commit_all();
    factkeep_conformance::block_on(factkeep_conformance::names_what_cannot_be_read(repo.open()));
}

/// Scenario: store: A long part is there already
#[test]
fn a_note_with_a_long_name_stays_readable() {
    let repo = Repo::new();
    let long = format!("old/{}", "a".repeat(250));
    repo.put(&format!("{long}.md"), "---\nstatus: supported\nvalue: 1\n---\n");
    repo.commit_all();
    block_on(factkeep_conformance::keeps_a_long_part_readable(repo.open(), &long));
}
