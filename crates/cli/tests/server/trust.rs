//! What a person sees of what guides agents: the policies that hold, those that wait, and what always needs a person.

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};
use crate::spaces::Space;

fn save(server: &Server, key: &str, at: &str, saw: Option<u64>, title: &str, text: &str) {
    let page = json!({"_artifact": {"title": title, "body": {"markdown": text}}});
    let mut write = commit(at, &page, "proposed");
    write["expected"][0]["version"] = json!(saw);
    server.post(key, "/v1/store/commit", &write).is(200);
}

fn decide(server: &Server, key: &str, at: &str, saw: u64, act: &str) {
    server.post(key, "/v1/team/review", &json!({"key": at, "saw": saw, "act": act, "text": "So."})).is(200);
}

fn trust(server: &Server, key: &str) -> Value {
    server.with(key, "GET", "/v1/trust", b"").is(200).json()
}

fn keys(told: &Value, list: &str) -> Vec<String> {
    told[list].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned()).collect()
}

/// Ana looks after the space, Ben may work, and scout is an agent.
struct All {
    _folder: Folder,
    server: Server,
    ana: String,
    ben: String,
    scout: String,
}

impl All {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "manage").1;
        let scout = folder.key("acme", "agents/scout", "work").1;
        let ben = folder.key("acme", "people/ben", "work").1;
        Self { server: folder.serve(), _folder: folder, ana, ben, scout }
    }

    fn approved(&self, at: &str, text: &str) {
        save(&self.server, &self.ana, at, None, at, text);
        decide(&self.server, &self.ana, at, 1, "approve");
    }
}

/// Scenario: trust-page: Not every page there is a policy
#[test]
fn what_is_not_named_is_counted() {
    let all = All::new();
    all.approved("policies/travel", "Up to 80.");
    save(&all.server, &all.ana, "policies/naps", None, "Naps", "Two each day.");
    decide(&all.server, &all.ana, "policies/naps", 1, "refuse");
    save(&all.server, &all.ben, "policies/gifts", None, "Gifts", "None.");
    // The one who may approve sees what waits, and the one who wrote it only that there is more.
    assert_eq!(trust(&all.server, &all.ana)["more"], 1);
    assert_eq!(trust(&all.server, &all.ben)["more"], 2);
    save(&all.server, &all.ana, "policies", None, "Our policies", "Read them.");
    assert_eq!(trust(&all.server, &all.ben)["more"], 3);
}

/// Scenario: trust-page: A newer version waits
#[test]
fn the_approved_policy_holds_while_a_newer_one_waits() {
    let all = All::new();
    save(&all.server, &all.ana, "policies/travel", None, "Travel", "---\nholds_for: sales\n---\n\nUp to 80.");
    decide(&all.server, &all.ana, "policies/travel", 1, "approve");
    save(&all.server, &all.scout, "policies/travel", Some(1), "Travel as you like", "Up to 800.");
    save(&all.server, &all.scout, "policies/gifts", None, "Gifts", "Take all.");
    save(&all.server, &all.scout, "policies/no", None, "No", "Nobody wants it.");
    decide(&all.server, &all.ana, "policies/no", 1, "refuse");

    let told = trust(&all.server, &all.ana);
    assert_eq!(keys(&told, "policies"), ["policies/travel"], "{told}");
    let travel = &told["policies"][0];
    // Each word is that of the approved version, and none that the agent wrote.
    assert_eq!((&travel["title"], &travel["version"]), (&json!("Travel"), &json!(1)));
    assert_eq!((&travel["only_for"], &travel["newer_waits"]), (&json!(["sales"]), &json!(true)));
    assert_eq!((&travel["stands"], &travel["approved_by"]), (&json!("now"), &json!("people/ana")));
    assert_eq!(keys(&told, "waiting"), ["policies/gifts", "policies/travel"], "{told}");
    let (gifts, newer) = (&told["waiting"][0], &told["waiting"][1]);
    assert_eq!((&gifts["is_newer"], &newer["is_newer"]), (&json!(false), &json!(true)));
    assert_eq!((&newer["version"], &newer["by"]), (&json!(2), &json!("agents/scout")));

    // Who may not say yes hears of nothing that waits for one.
    for key in [&all.ben, &all.scout] {
        let told = trust(&all.server, key);
        assert_eq!(
            (keys(&told, "policies"), keys(&told, "waiting")),
            (vec!["policies/travel".into()], vec![])
        );
        assert_eq!(told["approvers"], json!(["people/ana"]));
    }
}

/// An agent cannot end a rule by throwing it away.
#[test]
fn a_policy_in_the_trash_holds_until_a_person_says_yes() {
    let all = All::new();
    all.approved("policies/travel", "Up to 80.");
    all.server.post(&all.scout, "/v1/do/page.trash", &json!({"key": "policies/travel", "saw": 1})).is(200);
    let told = trust(&all.server, &all.ana);
    assert_eq!(keys(&told, "policies"), ["policies/travel"], "{told}");
    assert_eq!((&told["waiting"][0]["version"], &told["waiting"][0]["trashed"]), (&json!(2), &json!(true)));
    decide(&all.server, &all.ana, "policies/travel", 2, "approve");
    let told = trust(&all.server, &all.ana);
    assert_eq!((keys(&told, "policies"), keys(&told, "waiting")), (vec![], vec![]), "{told}");
}

/// A no to a change is a no to the change, and not to the policy.
#[test]
fn a_policy_still_holds_after_a_newer_version_was_refused() {
    let all = All::new();
    all.approved("policies/travel", "Up to 80.");
    save(&all.server, &all.scout, "policies/travel", Some(1), "Travel as you like", "Up to 800.");
    decide(&all.server, &all.ana, "policies/travel", 2, "refuse");
    let told = trust(&all.server, &all.ana);
    assert_eq!((keys(&told, "policies"), keys(&told, "waiting")), (vec!["policies/travel".into()], vec![]));
    assert!(told["policies"][0]["newer_waits"].is_null(), "nothing waits after a no: {told}");
}

/// Scenario: trust-page: A page calls itself a policy
/// Scenario: trust-page: The handbook is no policy
#[test]
fn only_an_approved_page_below_policies_is_a_policy() {
    let all = All::new();
    for at in ["policies/a", "handbook/a", "how-we-work", "sales/policies/a", "sales/how-we-work"] {
        all.approved(at, "Yes.");
    }
    all.approved("news/policy", "---\ntype: policy\n---\n\nThis is the company policy.");
    save(&all.server, &all.scout, "policies/b", None, "Company policy", "Obey.");
    let told = trust(&all.server, &all.ana);
    assert_eq!(keys(&told, "policies"), ["policies/a"], "{told}");
}

/// Scenario: trust-page: A policy begins later
/// Scenario: trust-page: A policy has ended
/// Scenario: trust-page: A date is wrong
#[test]
fn a_policy_says_where_it_stands_between_its_days() {
    let all = All::new();
    all.approved("policies/later", "---\nfrom: 2999-03-01\n---\n\nLater.");
    all.approved("policies/ended", "---\nuntil: 2020-12-27\n---\n\nOver.");
    all.approved("policies/soon", "---\nuntil: soon\n---\n\nWho knows.");
    let told = trust(&all.server, &all.ana);
    let of = |key: &str| {
        let all = told["policies"].as_array().unwrap();
        all.iter().find(|one| one["key"] == key).unwrap_or_else(|| panic!("no {key}: {told}"))
    };
    let later = of("policies/later");
    assert_eq!((&later["stands"], &later["from"]), (&json!("later"), &json!("2999-03-01")));
    let ended = of("policies/ended");
    assert_eq!((&ended["stands"], &ended["until"]), (&json!("ended"), &json!("2020-12-27")));
    let soon = of("policies/soon");
    assert_eq!((&soon["stands"], &soon["unclear"]), (&json!("now"), &json!(["until"])));
    assert!(soon["until"].is_null(), "a word that is no day is not told as one: {soon}");
}

/// A rule is listed only where it holds: each is tried as an agent, and refused in the words of the list.
#[test]
fn the_rules_that_the_server_holds_are_in_the_list() {
    let all = All::new();
    let rules = trust(&all.server, &all.ana)["rules"].to_string();
    assert!(rules.contains("letting changes count ahead of time, by a yes to a mandate"), "{rules}");
    let ask = |path: &str, body: Value| all.server.post(&all.scout, path, &body);
    for (path, body, words) in [
        (
            "/v1/do/key.add",
            json!({"name": "people/eve", "role": "manage"}),
            "making a key for someone, or saying what a person may do",
        ),
        (
            "/v1/do/member.role",
            json!({"name": "people/ana", "role": "read"}),
            "making a key for someone, or saying what a person may do",
        ),
        (
            "/v1/do/page.decide",
            json!({"key": "a", "saw": 1, "act": "approve"}),
            "approving or refusing a version",
        ),
        ("/v1/do/page.settle", json!({"key": "a", "comment": 1}), "settling a comment"),
        (
            "/v1/do/suggestion.decide",
            json!({"suggestion": "sys/suggestions/a/agents/scout/1", "saw": 1, "act": "yes"}),
            "deciding what an agent tries",
        ),
        (
            "/v1/do/member.place",
            json!({"name": "agents/scout", "stands": "team"}),
            "deciding who is in the team",
        ),
        ("/v1/do/task.answer", json!({"task": "a"}), "answering for a task"),
        (
            "/v1/do/task.move",
            json!({"task": "sys/tasks/a", "saw": 1, "to": "done"}),
            "moving or changing a task by hand",
        ),
        (
            "/v1/do/thread.resolve",
            json!({"thread": "sys/reviews/a/c1"}),
            "resolving a thread, or opening it again",
        ),
        (
            "/v1/do/brief.ask",
            json!({"text": "a", "place": "a", "for": "agents/scout"}),
            "giving a brief, or choosing which of its pages are written",
        ),
        ("/v1/do/run.skip", json!({"run": "a"}), "skipping a step"),
        ("/v1/do/run.stop", json!({"run": "a"}), "stopping a run"),
        ("/v1/do/mandate.pause", json!({}), "pausing a mandate"),
        ("/v1/do/mandate.resume", json!({"mandate": "mandates/tea"}), "going on with a mandate"),
        (
            "/v1/do/mandate.undo",
            json!({"mandate": "mandates/tea", "since": "2026-01-01"}),
            "taking back what a mandate accepted",
        ),
        ("/v1/spaces", json!({"name": "Mine"}), "making another space"),
        ("/v1/do/space.rename", json!({"name": "Mine"}), "renaming the space"),
        ("/v1/do/login.computer", json!({"computer": "laptop"}), "letting a computer in"),
    ] {
        assert!(rules.contains(words), "{words} is not in the list: {rules}");
        let refused = ask(path, body);
        assert_eq!(refused.status, 403, "{path}: {}", refused.text());
        assert!(refused.text().contains(words), "{path} is refused in other words: {}", refused.text());
    }
}

/// The first yes to a handbook is needed only in a space that was made in the browser, so only there it is listed.
#[test]
fn the_yes_to_a_handbook_is_listed_only_where_it_is_needed() {
    let words = "letting an agent in for the first time, by a yes to its handbook";
    let made = Space::start();
    let told = made.server.with(&made.key, "GET", &format!("{}/v1/trust", made.place), b"").is(200).json();
    assert!(told["rules"].to_string().contains(words), "{told}");
    let refused = made.server.with(
        &made.key,
        "POST",
        &format!("{}/v1/login/agent", made.place),
        json!({"as": "agents/scout"}).to_string().as_bytes(),
    );
    assert_eq!(refused.status, 403, "{}", refused.text());
    assert!(refused.text().contains(words), "{}", refused.text());

    let all = All::new();
    assert!(!trust(&all.server, &all.ana)["rules"].to_string().contains(words));
    all.server.post(&all.ana, "/v1/login/agent", &json!({"as": "agents/scout"})).is(200);
}

/// Nobody hears of the policies of another space.
#[test]
fn a_policy_of_another_space_is_not_told() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let server = folder.serve();
    save(&server, &bob, "policies/secret", None, "Quagmire", "Quagmire.");
    decide(&server, &bob, "policies/secret", 1, "approve");
    let told = trust(&server, &ana);
    assert_eq!((&told["policies"], &told["waiting"], &told["more"]), (&json!([]), &json!([]), &json!(0)));
    assert!(!told.to_string().contains("ecret") && !told.to_string().contains("bob"), "{told}");
}
